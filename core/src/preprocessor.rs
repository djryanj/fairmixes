// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use chrono::{DateTime, Utc};
use rayon::prelude::*;
use sanitize_filename::sanitize;

use faircamp_util::ffs;

use crate::{
    AudioMeta,
    Cancelled,
    Context,
    Cache,
    Locale,
    ReleaseRef,
    Processing,
    ProcBackgroundAsset,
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

#[derive(Debug)]
pub enum PreprocessingError {
    Cancelled,
    DecodingError(String),
    FilesystemError(ffs::Error)
}

impl From<Cancelled> for PreprocessingError {
    fn from(_: Cancelled) -> PreprocessingError {
        PreprocessingError::Cancelled
    }
}

impl From<ffs::Error> for PreprocessingError {
    fn from(error: ffs::Error) -> PreprocessingError {
        PreprocessingError::FilesystemError(error)
    }
}

impl From<String> for PreprocessingError {
    fn from(error: String) -> PreprocessingError {
        PreprocessingError::DecodingError(error)
    }
}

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
    track: &Track
) -> String {
    let number = match track.number() {
        Some(number) => format!("{} ", TrackNumber(number).double_digit_zero_padded()),
        None => String::new()
    };

    let title = sanitize(track.title());

    if number.len() + title.chars().count() > max_chars {
        let truncated_title = String::from_iter(
            title
                .chars()
                .take(max_chars - 6)
                .collect::<Vec<char>>()
        );

        return format!("{number}{truncated_title}...");
    }

    let track_artists = track.artists(site);

    if track_artists.is_empty() {
        return format!("{number}{title}");
    }

    let track_artists_joined = track_artists
        .iter()
        .map(|artist| sanitize(&artist))
        .collect::<Vec<String>>()
        .join(", ");

    let number_artists_and_title = format!(
        "{number}{track_artists_joined} - {title}"
    );

    if number_artists_and_title.chars().count() > max_chars {
         format!("{number}{title}")
    } else {
        number_artists_and_title
    }
}

pub fn ensure_meta_and_peaks<R: Reporter>(
    context: &Context,
    processing: &Processing<R>,
    track: &Track
) -> Result<(), PreprocessingError> {
    if let Some(audio_view) = &track.audio_view {
        let needs_extraction = {
            let audio_mutable = audio_view.mutable.lock().unwrap();
            audio_mutable.meta.is_none() || audio_mutable.peaks.is_none()
        };

        if needs_extraction {
            processing.cancellation_checkpoint::<PreprocessingError>()?;

            let (audio_meta, peaks) = AudioMeta::extract(
                context,
                audio_view.format_family,
                processing,
                &audio_view.file_meta.path
            )?;

            let mut audio_mutable = audio_view.mutable.lock().unwrap();

            audio_mutable.meta = Some(audio_meta);
            audio_mutable.peaks = Some(peaks);

            let audio_mutable_snapshot = audio_mutable.clone();

            audio_view
                .to_snapshot(audio_mutable_snapshot)
                .persist(&context.cache_dir)?;
        }
    }

    Ok(())
}

/// Transforms the site from its original state (as read from the site
/// source directory) into its preprocessed, renderable state, i.e. with all
/// necessary audio, image and zip archive files generated. The resulting
/// [ProcSite] tree contains only "baked" and fully processed data and
/// absolute file references to disk, meaning, it can be used to render the
/// site without needing to access the [Cache] or [Site] any further.
pub fn preprocess<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    cache: &Mutex<Cache>,
    context: &Context,
    processing: &Processing<R>,
    site: &Site
) -> Result<ProcSite, PreprocessingError> {
    let language_code = site.language();
    let locale = Locale::from_code(&language_code);

    let mut catalogs = site.published_catalogs()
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
        .collect::<Result<_, _>>()?;

    let mut artists = site.published_artists()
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
        .collect::<Result<_, _>>()?;

    let mut releases = site.published_releases()
        .iter()
        .map(|release| {
            match release {
                ReleaseRef::Multitrack(multitrack) => {
                    // TODO: This always computes peaks, even if we don't need
                    // them - potentially optimize
                    multitrack.published_tracks_unsorted()
                        .par_iter()
                        .try_for_each(|track| {
                            ensure_meta_and_peaks(
                                context,
                                processing,
                                track
                            )
                        })?;

                    let proc_multitrack = preprocess_multitrack(
                        build_invocation_time,
                        cache,
                        context,
                        &locale,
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
                    )?;

                    let tag_mapping_option = if let Some(audio_view) = &track.audio_view {
                        let tag_mapping = TagMapping::for_standalone_track(
                            audio_view,
                            site,
                            track,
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
                        track
                    )?;

                    Ok(ProcRelease::Track(proc_track))
                }
            }
        })
        .collect::<Result<_, PreprocessingError>>()?;

    let site_assets = site.assets()
        .iter()
        .map(|site_asset| ProcSiteAsset::from(site_asset))
        .collect();

    let site_metadata = site.metadata()
        .map(|site_metadata| ProcSiteMetadata::from(site.assets(), site_metadata));

    let forced_site_title = site.forced_title(context);

    let homepage_title = ProcSite::ensure_homepage(
        &mut artists,
        &mut catalogs,
        forced_site_title,
        &mut releases
    );

    let title = site.title()
        .map(|title| title.to_string())
        .unwrap_or(homepage_title);

    let proc_site = ProcSite {
        artist_attribution: site.artist_attribution(),
        artists,
        base_url: site.base_url().cloned(),
        catalogs,
        clean_urls: site.clean_urls(),
        faircamp_signature: site.faircamp_signature(),
        favicon: site.favicon().clone(),
        language_code,
        links: site.links().to_vec(),
        releases,
        site_assets,
        site_metadata,
        title,
        url_salt: site.url_seed().to_salt()
    };

    Ok(proc_site)
}

fn preprocess_theme<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    context: &Context,
    processing: &Processing<R>,
    theme: Theme
) -> Result<ProcTheme, PreprocessingError> {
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
        font: theme.font,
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
) -> Result<ProcThemePaint, PreprocessingError> {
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
            )?;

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
