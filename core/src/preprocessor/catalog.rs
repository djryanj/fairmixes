// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{DateTime, Utc};

use crate::{
    Catalog,
    Context,
    PreprocessingError,
    Processing,
    ProcArtistImage,
    ProcCatalog,
    ProcFeedImage,
    ProcPodcastMeta,
    Reporter,
    Site
};
use crate::markdown;

use super::preprocess_theme;

pub fn preprocess_catalog<R: Reporter>(
    build_invocation_time: DateTime<Utc>,
    catalog: &Catalog,
    context: &Context,
    processing: &Processing<R>,
    site: &Site
) -> Result<ProcCatalog, PreprocessingError> {
    // Preprocess catalog theme
    let catalog_theme = preprocess_theme(
        build_invocation_time,
        context,
        processing,
        catalog.theme()
    )?;

    let mut feed_image = None;
    let mut image = None;

    if let Some(image_view) = catalog.image() {
        let content_hash = image_view.hash.as_url_safe_base64();
        let source_path = &image_view.file_meta.path;

        let mut image_mutable = image_view.mutable.lock().unwrap();

        // Write home image as poster image for homepage
        let artist_assets = image_mutable.artist_assets(
            context,
            processing,
            source_path
        )?;

        image = Some(ProcArtistImage::from(
            artist_assets,
            content_hash.clone(),
            context,
            catalog.image_description().cloned()
        ));

        // Write home image as feed image
        if site.base_url().is_some() && catalog.feeds().any_requested() {
            let source_path = &image_view.file_meta.path;

            let feed_image_asset = image_mutable.feed_asset(
                context,
                processing,
                source_path
            )?;

            feed_image = Some(ProcFeedImage::from(
                content_hash,
                context,
                catalog.image_description().cloned(),
                feed_image_asset
            ));
        }

        image_view
            .to_snapshot(image_mutable.clone())
            .persist(&context.cache_dir)?;
    }

    let more = catalog.more()
        .map(|more| markdown::to_html_and_stripped(site.base_url(), more));

    let podcast = ProcPodcastMeta {
        categories: catalog.podcast_categories().to_vec(),
        explicit: catalog.podcast_explicit()
    };

    let proc_catalog = ProcCatalog {
        copy_link: catalog.copy_link(),
        discoverable: catalog.discoverable(),
        external_page: catalog.external_page().cloned(),
        feed_image,
        feeds: catalog.feeds().into(),
        homepage: catalog.homepage(),
        image,
        links: catalog.links().to_vec(),
        local_page: catalog.local_page(),
        m3u: catalog.m3u(),
        more,
        more_label: catalog.more_label().cloned(),
        permalink: catalog.permalink().value,
        platform_integration: catalog.platform_integration(),
        podcast,
        published: catalog.published(),
        source_path: catalog.source_path.normalized().to_string(),
        synopsis: catalog.synopsis().cloned(),
        theme: catalog_theme,
        title: catalog.title().to_string(),
        unlisted: catalog.unlisted(),
        updated: catalog.updated()
    };

    Ok(proc_catalog)
}
