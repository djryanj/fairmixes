// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io;
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use rayon::prelude::*;
use sanitize_filename::sanitize;

use crate::{
    AudioMeta,
    Context,
    Cache,
    Catalog,
    FlatReleaseRef,
    Processing,
    ProcArtistImage,
    ProcBackgroundAsset,
    ProcCatalog,
    ProcFeedImage,
    ProcFlatRelease,
    ProcPodcastMeta,
    ProcSiteAsset,
    ProcSiteMetadata,
    ProcTheme,
    ProcThemePaint,
    Reporter,
    TagMapping,
    ThemeMode,
    ThemePaint,
    ThemeResolved,
    Track,
    TrackNumber
};
use crate::markdown;

mod artist;
mod release;
mod track;

use artist::preprocess_artist;
use release::preprocess_release;
use track::preprocess_track;

/// For assets written directly to the filesystem we use a stricter max
/// character limit to account for long path prefixes caused by excessive
/// nesting.
const ASSET_BASENAME_ON_FILESYSTEM_MAX_CHARS: usize = 64;

/// Use the gathered manifest data and tag metadata for the track to compute
/// the basename for audio files and folders we are writing in our build
/// directory and in release archives.
pub fn compute_track_asset_basename(
    catalog: &Catalog,
    max_chars: usize,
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

    let track_artists = track.artists(catalog);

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

/// Transforms the catalog from its original state (as read from the catalog
/// source directory) into its preprocessed, renderable state, i.e. with all
/// necessary audio, image and zip archive files generated. The resulting
/// [ProcCatalog] tree contains only "baked" and fully processed data and
/// absolute file references to disk, meaning, it can be used to render the
/// site without needing to access the [Cache] or [Catalog] any further.
pub fn preprocess<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    cache: &Mutex<Cache>,
    catalog: &Catalog,
    context: &Context,
    processing: &Processing<R>
) -> Result<ProcCatalog, io::Error> {
    // Preprocess catalog theme
    let catalog_theme = preprocess_theme(
        build_invocation_time,
        context,
        processing,
        catalog.theme.resolved()
    )?;

    let mut feed_image = None;
    let mut home_image = None;

    if let Some(described_image) = &catalog.home_image {
        let content_hash = described_image.hash.as_url_safe_base64();
        let source_path = &described_image.file_meta.path;

        let mut image_mutable = described_image.mutable.lock().unwrap();

        // Write home image as poster image for homepage
        let artist_assets = image_mutable.artist_assets(
            context,
            processing,
            source_path
        );

        home_image = Some(ProcArtistImage::from(
            artist_assets,
            content_hash.clone(),
            context,
            described_image.description.clone()
        ));

        // Write home image as feed image
        if catalog.base_url.is_some() && catalog.feeds.resolved().any_requested() {
            let source_path = &described_image.file_meta.path;

            let feed_image_asset = image_mutable.feed_asset(
                context,
                processing,
                source_path
            );

            feed_image = Some(ProcFeedImage::from(
                content_hash,
                context,
                described_image.description.clone(),
                feed_image_asset
            ));
        }

        described_image
            .to_snapshot(image_mutable.clone())
            .persist(&context.cache_dir)?;
    }

    let mut artists = Vec::new();

    for artist in catalog.published_artists_ref() {
        let proc_artist = preprocess_artist(
            artist,
            build_invocation_time,
            catalog,
            context,
            processing
        )?;

        artists.push(proc_artist);
    }

    let mut releases = Vec::new();
    for flat_release in &catalog.releases_ref() {
        match flat_release {
            FlatReleaseRef::Multitrack(release) => {
                // TODO: This always computes peaks, even if we don't need
                // them - potentially optimize
                release.tracks_ref()
                    .par_iter()
                    .for_each(|track| {
                        ensure_meta_and_peaks(
                            context,
                            processing,
                            track
                        );
                    });

                let proc_release = preprocess_release(
                    build_invocation_time,
                    cache,
                    catalog,
                    context,
                    processing,
                    release
                )?;

                releases.push(ProcFlatRelease::Multitrack(proc_release));
            }
            FlatReleaseRef::Track(track) => {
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
                        catalog,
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
                    catalog,
                    context,
                    processing,
                    None,
                    &tag_mapping_option,
                    track,
                    track_number
                )?;

                releases.push(ProcFlatRelease::Track(proc_track));
            }
        }
    }

    let more = catalog.more
        .as_ref()
        .map(|more| markdown::to_html_and_stripped(&catalog.base_url, more));

    let podcast = ProcPodcastMeta {
        categories: catalog.podcast.categories.resolved().clone(),
        explicit: *catalog.podcast.explicit.resolved()
    };

    let site_assets = catalog.site_assets
        .iter()
        .map(|site_asset| ProcSiteAsset::from(site_asset))
        .collect();

    let site_metadata = catalog.site_metadata
        .as_ref()
        .map(|site_metadata| ProcSiteMetadata::from(site_metadata));

    let proc_catalog = ProcCatalog {
        artists,
        base_url: catalog.base_url.clone(),
        clean_urls: catalog.clean_urls,
        copy_link: *catalog.copy_link.resolved(),
        faircamp_signature: catalog.faircamp_signature,
        feature_support_artists: catalog.feature_support_artists,
        favicon: catalog.favicon.clone(),
        feed_image,
        feeds: catalog.feeds.resolved().clone(),
        home_image,
        label_mode: catalog.label_mode,
        language_code: catalog.locale.language_code.clone(),
        links: catalog.links.clone(),
        m3u: *catalog.m3u.resolved(),
        more,
        more_label: catalog.more_label.resolved().clone(),
        opengraph: *catalog.opengraph.resolved(),
        podcast,
        releases,
        show_support_artists: catalog.show_support_artists,
        site_assets,
        site_metadata,
        synopsis: catalog.synopsis.clone(),
        theme: catalog_theme,
        title: catalog.title(context),
        url_salt: catalog.url_salt.clone()
    };

    Ok(proc_catalog)
}

fn preprocess_theme<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    context: &Context,
    processing: &Processing<R>,
    theme: ThemeResolved
) -> Result<ProcTheme, io::Error> {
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
        round_corners: *theme.round_corners,
        waveforms: *theme.waveforms
    };

    Ok(proc_theme)
}

fn preprocess_theme_paint<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    context: &Context,
    paint: &ThemePaint,
    processing: &Processing<R>
) -> Result<ProcThemePaint, io::Error> {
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
