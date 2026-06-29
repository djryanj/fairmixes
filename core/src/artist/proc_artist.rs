// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    ArtistAsset,
    ArtistAssets,
    Context,
    HtmlAndStripped,
    Link,
    PlatformIntegration,
    ProcFeedImage,
    ProcFeeds,
    ProcPodcastMeta,
    ProcTheme
};

/// A preprocessed artist (transformed from the original [Artist]).
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcArtist {
    pub aliases: Vec<String>,
    pub copy_link: bool,
    pub discoverable: bool,
    pub external_page: Option<String>,
    pub feed_image: Option<ProcFeedImage>,
    pub feeds: ProcFeeds,
    pub homepage: bool,
    pub image: Option<ProcArtistImage>,
    pub links: Vec<Link>,
    pub local_page: bool,
    pub m3u: bool,
    pub more: Option<HtmlAndStripped>,
    pub more_label: Option<String>,
    pub name: String,
    pub permalink: String,
    pub platform_integration: PlatformIntegration,
    pub podcast: ProcPodcastMeta,
    pub published: Option<DateTime<Utc>>,
    pub source_path: String,
    pub synopsis: Option<String>,
    pub theme: ProcTheme,
    pub unlisted: bool,
    pub updated: Option<DateTime<Utc>>
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcArtistImage {
    pub content_hash: String,
    pub description: Option<String>,
    pub fixed_max_320: ProcArtistImageAsset,
    pub fixed_max_480: Option<ProcArtistImageAsset>,
    pub fixed_max_640: Option<ProcArtistImageAsset>,
    pub fluid_max_640: ProcArtistImageAsset,
    pub fluid_max_960: Option<ProcArtistImageAsset>,
    pub fluid_max_1280: Option<ProcArtistImageAsset>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcArtistImageAsset {
    pub path: PathBuf,
    pub format: String,
    pub height: u32,
    pub size: u64,
    pub width: u32
}

impl ProcArtist {
    // TODO: We might want to precompute and store this combined condition
    // (non-unlisted + discoverable + local page, etc.) already at preprocess
    // time, as in the renderer context it's fine to merge these properties?
    /// Whether the artist is non-unlisted, discoverable and has a local or
    /// external page that can be linked to
    pub fn discoverable(&self) -> bool {
        !self.unlisted && self.discoverable && (self.local_page || self.external_page.is_some())
    }
}

impl ProcArtistImage {
    pub fn all_assets(&self) -> Vec<&ProcArtistImageAsset> {
        let mut result = Vec::with_capacity(4);

        result.push(&self.fixed_max_320);
        if let Some(asset) = &self.fixed_max_480 { result.push(asset); }
        if let Some(asset) = &self.fixed_max_640 { result.push(asset); }
        result.push(&self.fluid_max_640);
        if let Some(asset) = &self.fluid_max_960 { result.push(asset); }
        if let Some(asset) = &self.fluid_max_1280 { result.push(asset); }

        result
    }

    pub fn from(
        artist_assets: &ArtistAssets,
        content_hash: String,
        context: &Context,
        description: Option<String>
    ) -> ProcArtistImage {
            let fixed_max_320 = ProcArtistImageAsset::from(&artist_assets.fixed_max_320, context);
            let fluid_max_640 = ProcArtistImageAsset::from(&artist_assets.fluid_max_640, context);

            let fixed_max_480 = artist_assets.fixed_max_480
                .as_ref()
                .map(|artist_asset| ProcArtistImageAsset::from(artist_asset, context));

            let fixed_max_640 = artist_assets.fixed_max_640
                .as_ref()
                .map(|artist_asset| ProcArtistImageAsset::from(artist_asset, context));

            let fluid_max_960 = artist_assets.fluid_max_960
                .as_ref()
                .map(|artist_asset| ProcArtistImageAsset::from(artist_asset, context));

            let fluid_max_1280 = artist_assets.fluid_max_1280
                .as_ref()
                .map(|artist_asset| ProcArtistImageAsset::from(artist_asset, context));


        ProcArtistImage {
            content_hash,
            fixed_max_320,
            fixed_max_480,
            fixed_max_640,
            fluid_max_640,
            fluid_max_960,
            fluid_max_1280,
            description
        }
    }
}

impl ProcArtistImageAsset {
    pub fn from(
        artist_asset: &ArtistAsset,
        context: &Context
    ) -> ProcArtistImageAsset {
        ProcArtistImageAsset {
            path: context.cache_dir.join(&artist_asset.filename),
            format: artist_asset.format.clone(),
            height: artist_asset.height,
            size: artist_asset.filesize_bytes,
            width: artist_asset.width
        }
    }
}
