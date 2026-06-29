// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{DateTime, Utc};

use crate::{
    Artist,
    Context,
    PreprocessingError,
    Processing,
    ProcArtist,
    ProcArtistImage,
    ProcFeedImage,
    ProcPodcastMeta,
    Reporter,
    Site
};
use crate::markdown;

use super::preprocess_theme;

pub fn preprocess_artist<R: Reporter>(
    artist: &Artist,
    build_invocation_time: DateTime<Utc>,
    context: &Context,
    processing: &Processing<R>,
    site: &Site
) -> Result<ProcArtist, PreprocessingError> {
    let mut feed_image = None;
    let mut image = None;

    if let Some(image_reference) = artist.image() {
        let content_hash = image_reference.hash.as_url_safe_base64();
        let source_path = &image_reference.file_meta.path;

        // Write artist image as poster image

        let mut image_mutable = image_reference.mutable.lock().unwrap();

        let artist_assets = image_mutable.artist_assets(
            context,
            processing,
            source_path
        )?;

        image = Some(ProcArtistImage::from(
            artist_assets,
            content_hash.clone(),
            context,
            artist.image_description().cloned()
        ));

        // Write artist image as feed image
        if site.base_url().is_some() && artist.feeds().any_requested() {
            let source_path = &image_reference.file_meta.path;

            let feed_image_asset = image_mutable.feed_asset(
                context,
                processing,
                source_path
            )?;

            feed_image = Some(ProcFeedImage::from(
                content_hash,
                context,
                artist.image_description().cloned(),
                feed_image_asset
            ));
        }

        image_reference
            .to_snapshot(image_mutable.clone())
            .persist(&context.cache_dir)?;
    }

    let more = artist.more()
        .map(|more| markdown::to_html_and_stripped(site.base_url(), more));

    let podcast = ProcPodcastMeta {
        categories: artist.podcast_categories().to_vec(),
        explicit: artist.podcast_explicit()
    };

    // Preprocess artist theme
    let theme = preprocess_theme(
        build_invocation_time,
        context,
        processing,
        artist.theme()
    )?;

    let proc_artist = ProcArtist {
        aliases: artist.aliases(),
        copy_link: artist.copy_link(),
        discoverable: artist.discoverable(),
        external_page: artist.external_page().cloned(),
        feed_image,
        feeds: artist.feeds().into(),
        homepage: artist.homepage(),
        image,
        links: artist.links().to_vec(),
        local_page: artist.local_page(),
        m3u: artist.m3u(),
        more,
        more_label: artist.more_label().cloned(),
        name: artist.name().to_string(),
        permalink: artist.permalink().value,
        platform_integration: artist.platform_integration(),
        podcast,
        published: artist.published(),
        source_path: artist.source_path.normalized().to_string(),
        synopsis: artist.synopsis().cloned(),
        theme,
        unlisted: artist.unlisted(),
        updated: artist.updated()
    };

    Ok(proc_artist)
}
