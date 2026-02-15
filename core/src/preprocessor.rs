// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later


use chrono::{DateTime, Utc};
use sanitize_filename::sanitize;

use crate::{
    Context,
    Cache,
    Catalog,
    FlatReleaseRef,
    Processing,
    ProcArtist,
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

/// Transforms the catalog from its original state (as read from the catalog
/// source directory) into its preprocessed, renderable state, i.e. with all
/// necessary audio, image and zip archive files generated. The resulting
/// [ProcCatalog] tree contains only "baked" and fully processed data and
/// absolute file references to disk, meaning, it can be used to render the
/// site without needing to access the [Cache] or [Catalog] any further.
pub fn preprocess<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    cache: &mut Cache,
    catalog: &Catalog,
    context: &Context,
    processing: &Processing<R>
) -> ProcCatalog {
    // Preprocess catalog theme
    let catalog_theme = preprocess_theme(
        build_invocation_time,
        context,
        catalog.theme.resolved()
    );

    let mut feed_image = None;
    let mut home_image = None;

    if let Some(described_image) = &catalog.home_image {
        let mut image_mut = described_image.borrow_mut();
        let source_path = &described_image.file_meta.path;

        let content_hash = image_mut.hash.as_url_safe_base64();

        // Write home image as poster image for homepage
        let artist_assets = image_mut.artist_assets(context, source_path);

        home_image = Some(ProcArtistImage::from(
            artist_assets,
            content_hash.clone(),
            context,
            described_image.description.clone()
        ));

        // Write home image as feed image
        if catalog.base_url.is_some() && catalog.feeds.resolved().any_requested() {
            let source_path = &described_image.file_meta.path;

            let feed_image_asset = image_mut.feed_asset(context, source_path);

            feed_image = Some(ProcFeedImage::from(
                content_hash,
                context,
                described_image.description.clone(),
                feed_image_asset
            ));
        }

        image_mut.persist_to_cache(&context.cache_dir);
    }

    let artists = catalog.published_artists_ref()
        .iter()
        .map(|artist| {
            preprocess_artist(
                artist,
                build_invocation_time,
                catalog,
                context
            )
        })
        .collect::<Vec<ProcArtist>>();

    let mut releases = Vec::new();
    for flat_release in &catalog.releases_ref() {
        match flat_release {
            FlatReleaseRef::Multitrack(release) => {
                let proc_release = preprocess_release(
                    build_invocation_time,
                    cache,
                    catalog,
                    context,
                    &processing,
                    release
                );

                releases.push(ProcFlatRelease::Multitrack(proc_release));
            }
            FlatReleaseRef::Track(track) => {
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
                    &processing,
                    None,
                    &tag_mapping_option,
                    track,
                    track_number
                );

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

    ProcCatalog {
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
    }
}

fn preprocess_theme(
    build_invocation_time: DateTime<Utc>,
    context: &Context,
    theme: ThemeResolved
) -> ProcTheme {
    let dark = match theme.mode {
        ThemeMode::Adaptive |
        ThemeMode::Dark => {
            let paint = preprocess_theme_paint(build_invocation_time, context, &theme.dark);
            Some(paint)
        }
        ThemeMode::Light => None
    };

    let light = match theme.mode {
        ThemeMode::Adaptive |
        ThemeMode::Light => {
            let paint = preprocess_theme_paint(build_invocation_time, context, &theme.light);
            Some(paint)
        }
        ThemeMode::Dark => None
    };

    ProcTheme {
        dark,
        font: theme.font.clone(),
        light,
        round_corners: *theme.round_corners,
        waveforms: *theme.waveforms
    }
}

fn preprocess_theme_paint(
    build_invocation_time: DateTime<Utc>,
    context: &Context,
    paint: &ThemePaint
) -> ProcThemePaint {
    // Preprocess theme background image
    let background_image = paint.background_image
        .as_ref()
        .map(|image| {
            let mut image_mut = image.borrow_mut();
            let source_path = &image.file_meta.path;

            let content_hash = image_mut.hash.as_url_safe_base64();

            let asset = image_mut.background_asset(
                build_invocation_time,
                context,
                source_path
            );

            let path = context.cache_dir.join(&asset.filename);
            let size = asset.filesize_bytes;

            // TODO: If the same background image is processed multiple times, we
            // somewhat needlessly persist it to cache on the second (and later)
            // passes. We could try to optimize that away somehow (also this should
            // maybe be part of image_mut.background_asset(...) already?).
            image_mut.persist_to_cache(&context.cache_dir);

            ProcBackgroundAsset {
                content_hash,
                path,
                size
            }
        });

    ProcThemePaint {
        accent_brightening: paint.accent_brightening(),
        accent_chroma: paint.accent_chroma(),
        accent_hue: paint.accent_hue(),
        background_alpha: paint.background_alpha(),
        background_image,
        base_chroma: paint.base_chroma(),
        base_hue: paint.base_hue(),
        dynamic_range: paint.dynamic_range()
    }
}
