// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use chrono::{DateTime, Utc};
use rayon::prelude::*;
use sanitize_filename::sanitize;

use faircamp_util::ffs;

use crate::{
    AudioMeta,
    Context,
    Cache,
    ReleaseRef,
    Processing,
    ProcArtist,
    ProcBackgroundAsset,
    ProcCatalog,
    ProcRelease,
    ProcSite,
    ProcSiteAsset,
    ProcSiteMetadata,
    ProcTheme,
    ProcThemePaint,
    Reporter,
    Site,
    TagMapping,
    Theme,
    ThemeMode,
    ThemePaint,
    Track,
    TrackNumber
};

mod artist;
mod catalog;
mod multitrack;
mod track;

use artist::preprocess_artist;
use catalog::preprocess_catalog;
use multitrack::preprocess_multitrack;
use track::preprocess_track;

/// For assets written directly to the filesystem we use a stricter max
/// character limit to account for long path prefixes caused by excessive
/// nesting.
const ASSET_BASENAME_ON_FILESYSTEM_MAX_CHARS: usize = 64;

/// Use the gathered manifest data and tag metadata for the track to compute
/// the basename for audio files and folders we are writing in our build
/// directory and in multitrack archives.
pub fn compute_track_asset_basename(
    max_chars: usize,
    site: &Site,
    track: &Track,
    track_number: TrackNumber
) -> String {
    let track_number_double_digit_zero_padded = track_number.double_digit_zero_padded();
    let track_title = sanitize(track.title());

    if track_title.chars().count() + 3 > max_chars {
        let truncated_track_title = String::from_iter(
            track_title
                .chars()
                .take(max_chars - 6)
                .collect::<Vec<char>>()
        );

        return format!("{track_number_double_digit_zero_padded} {truncated_track_title}...");
    }

    let track_artists = track.artists(site);

    if track_artists.is_empty() {
        return format!("{track_number_double_digit_zero_padded} {track_title}");
    }

    let track_artists_joined = track_artists
        .iter()
        .map(|artist| sanitize(&artist))
        .collect::<Vec<String>>()
        .join(", ");

    let track_number_artists_and_title = format!(
        "{track_number_double_digit_zero_padded} {track_artists_joined} - {track_title}"
    );

    if track_number_artists_and_title.chars().count() > max_chars {
         format!("{track_number_double_digit_zero_padded} {track_title}")
    } else {
        track_number_artists_and_title
    }
}

pub fn ensure_meta_and_peaks<R: Reporter>(
    context: &Context,
    processing: &Processing<R>,
    track: &Track
) -> Result<(), String> {
    if let Some(audio_view) = &track.audio_view {
        let needs_extraction = {
            let audio_mutable = audio_view.mutable.lock().unwrap();
            audio_mutable.meta.is_none() || audio_mutable.peaks.is_none()
        };

        if needs_extraction {
            match AudioMeta::extract(
                context,
                audio_view.format_family,
                processing,
                &audio_view.file_meta.path
            ) {
                Ok((audio_meta, peaks)) => {
                    let mut audio_mutable = audio_view.mutable.lock().unwrap();

                    audio_mutable.meta = Some(audio_meta);
                    audio_mutable.peaks = Some(peaks);

                    let audio_mutable_snapshot = audio_mutable.clone();

                    audio_view
                        .to_snapshot(audio_mutable_snapshot)
                        .persist(&context.cache_dir);
                }
                Err(err) => return Err(err)
            }
        }
    }

    Ok(())
}

/// Transforms the site from its original state (as read from the site
/// source directory) into its preprocessed, renderable state, i.e. with all
/// necessary audio, image and zip archive files generated. The resulting
/// [ProcSite] tree contains only "baked" and fully processed data and
/// absolute file references to disk, meaning, it can be used to render the
/// site without needing to access the [Cache] or [Catalog] any further.
pub fn preprocess<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    cache: &Mutex<Cache>,
    context: &Context,
    processing: &Processing<R>,
    site: &Site
) -> Result<ProcSite, ffs::Error> {
    let catalogs = site.catalogs_ref()
        .iter()
        .map(|catalog| {
            preprocess_catalog(
                build_invocation_time,
                catalog,
                context,
                processing,
                site
            )
        })
        .collect::<Result<Vec<ProcCatalog>, ffs::Error>>()?;

    let artists = site.published_artists_ref()
        .iter()
        .map(|artist| {
            preprocess_artist(
                artist,
                build_invocation_time,
                context,
                processing,
                site
            )
        })
        .collect::<Result<Vec<ProcArtist>, ffs::Error>>()?;

    let releases = site.releases_ref()
        .iter()
        .map(|release| {
            match release {
                ReleaseRef::Multitrack(multitrack) => {
                    // TODO: This always computes peaks, even if we don't need
                    // them - potentially optimize
                    multitrack.tracks_ref()
                        .par_iter()
                        .for_each(|track| {
                            ensure_meta_and_peaks(
                                context,
                                processing,
                                track
                            );
                        });

                    let proc_multitrack = preprocess_multitrack(
                        build_invocation_time,
                        cache,
                        context,
                        multitrack,
                        processing,
                        site
                    )?;

                    Ok(ProcRelease::Multitrack(proc_multitrack))
                }
                ReleaseRef::Track(track) => {
                    // TODO: This always computes peaks, even if we don't need
                    // them - potentially optimize
                    ensure_meta_and_peaks(
                        context,
                        processing,
                        track
                    );

                    let track_number = TrackNumber(1);

                    let tag_mapping_option = if let Some(audio_view) = &track.audio_view {
                        let tag_mapping = TagMapping::for_standalone_track(
                            audio_view,
                            site,
                            track,
                            track_number
                        );

                        Some(tag_mapping)
                    } else {
                        None
                    };

                    let proc_track = preprocess_track(
                        build_invocation_time,
                        cache,
                        context,
                        None,
                        processing,
                        site,
                        &tag_mapping_option,
                        track,
                        track_number
                    )?;

                    Ok(ProcRelease::Track(proc_track))
                }
            }
        })
        .collect::<Result<Vec<ProcRelease>, ffs::Error>>()?;

    let site_assets = site.assets()
        .iter()
        .map(|site_asset| ProcSiteAsset::from(site_asset))
        .collect();

    let site_metadata = site.metadata()
        .map(|site_metadata| ProcSiteMetadata::from(site_metadata));

    let proc_site = ProcSite {
        artists,
        base_url: site.base_url().cloned(),
        catalogs,
        clean_urls: site.clean_urls(),
        faircamp_signature: site.faircamp_signature(),
        feature_support_artists: site.feature_support_artists,
        favicon: site.favicon().clone(),
        label_mode: site.label_mode,
        language_code: site.locale.language_code.clone(),
        releases,
        show_support_artists: site.show_support_artists,
        site_assets,
        site_metadata,
        title: site.title(context),
        url_salt: site.url_salt.clone()
    };

    Ok(proc_site)
}

fn preprocess_theme<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    context: &Context,
    processing: &Processing<R>,
    theme: Theme
) -> Result<ProcTheme, ffs::Error> {
    let dark = match theme.mode {
        ThemeMode::Adaptive |
        ThemeMode::Dark => {
            let paint = preprocess_theme_paint(
                build_invocation_time,
                context,
                &theme.dark,
                processing
            )?;

            Some(paint)
        }
        ThemeMode::Light => None
    };

    let light = match theme.mode {
        ThemeMode::Adaptive |
        ThemeMode::Light => {
            let paint = preprocess_theme_paint(
                build_invocation_time,
                context,
                &theme.light,
                processing
            )?;

            Some(paint)
        }
        ThemeMode::Dark => None
    };

    let proc_theme = ProcTheme {
        dark,
        font: theme.font.clone(),
        light,
        round_corners: theme.round_corners,
        waveforms: theme.waveforms
    };

    Ok(proc_theme)
}

fn preprocess_theme_paint<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    context: &Context,
    paint: &ThemePaint,
    processing: &Processing<R>
) -> Result<ProcThemePaint, ffs::Error> {
    // Preprocess theme background image
    let background_image = match &paint.background_image {
        Some(image_view) => {
            let content_hash = image_view.hash.as_url_safe_base64();
            let source_path = &image_view.file_meta.path;

            let mut image_mutable = image_view.mutable.lock().unwrap();

            let asset = image_mutable.background_asset(
                build_invocation_time,
                context,
                processing,
                source_path
            );

            let path = context.cache_dir.join(&asset.filename);
            let size = asset.filesize_bytes;

            // TODO: If the same background image is processed multiple times, we
            // somewhat needlessly persist it to cache on the second (and later)
            // passes. We could try to optimize that away somehow (also this should
            // maybe be part of image_mutable.background_asset(...) already?).
            image_view
                .to_snapshot(image_mutable.clone())
                .persist(&context.cache_dir)?;

            let proc_background_asset = ProcBackgroundAsset {
                content_hash,
                path,
                size
            };

            Some(proc_background_asset)
        }
        None => None
    };

    let proc_theme_paint = ProcThemePaint {
        accent_brightening: paint.accent_brightening(),
        accent_chroma: paint.accent_chroma(),
        accent_hue: paint.accent_hue(),
        background_alpha: paint.background_alpha(),
        background_image,
        base_chroma: paint.base_chroma(),
        base_hue: paint.base_hue(),
        dynamic_range: paint.dynamic_range()
    };

    Ok(proc_theme_paint)
}
