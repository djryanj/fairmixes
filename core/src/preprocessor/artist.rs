// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{DateTime, Utc};

use crate::{
    Artist,
    Catalog,
    Context,
    ProcArtist,
    ProcArtistImage,
    ProcFeedImage,
    ProcPodcastMeta
};
use crate::markdown;

use super::preprocess_theme;

pub fn preprocess_artist(
    artist: &Artist,
    build_invocation_time: DateTime<Utc>,
    catalog: &Catalog,
    context: &Context
) -> ProcArtist {
    let mut feed_image = None;
    let mut image = None;

    if let Some(described_image) = &artist.image {
        // Write artist image as poster image
        let mut image_mut = described_image.borrow_mut();
        let source_path = &described_image.file_meta.path;

        let content_hash = image_mut.hash.as_url_safe_base64();

        let artist_assets = image_mut.artist_assets(context, source_path);

        image = Some(ProcArtistImage::from(
            artist_assets,
            content_hash.clone(),
            context,
            described_image.description.clone()
        ));

        // Write artist image as feed image
        if catalog.base_url.is_some() && artist.feeds.resolved().any_requested() {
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

    let more = artist.more
        .as_ref()
        .map(|more| markdown::to_html_and_stripped(&catalog.base_url, more));

    let podcast = ProcPodcastMeta {
        categories: artist.podcast.categories.resolved().clone(),
        explicit: *artist.podcast.explicit.resolved()
    };

    // Preprocess artist theme
    let theme = preprocess_theme(
        build_invocation_time,
        context,
        artist.theme.resolved()
    );

    ProcArtist {
        aliases: artist.aliases.clone(),
        copy_link: *artist.copy_link.resolved(),
        external_page: artist.external_page.clone(),
        feed_image,
        feeds: artist.feeds.resolved().clone(),
        image,
        index_page: artist.index_page,
        internal_page: artist.internal_page,
        links: artist.links.clone(),
        m3u: *artist.m3u.resolved(),
        more,
        more_label: artist.more_label.resolved().clone(),
        name: artist.name.clone(),
        permalink: artist.permalink().value,
        podcast,
        searchable: artist.searchable,
        synopsis: artist.synopsis.clone(),
        theme,
        unlisted: artist.unlisted
    }
}
