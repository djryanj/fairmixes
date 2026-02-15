// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    ProcArtistImage,
    ProcArtistImageAsset,
    ProcCover,
    ProcCoverAsset
};

use crate::Prefix;
use crate::paths::{
    artist_image_target_filename,
    cover_image_target_filename
};

pub struct ImgAttributes {
    pub src: String,
    pub srcset: String
}

impl ImgAttributes {
    pub fn for_artist_fixed(
        artist_image: &ProcArtistImage,
        prefix: Prefix
    ) -> ImgAttributes {
        let mut assets = Vec::with_capacity(4);

        assets.push(&artist_image.fixed_max_320);
        if let Some(asset) = &artist_image.fixed_max_480 { assets.push(asset); }
        if let Some(asset) = &artist_image.fixed_max_640 { assets.push(asset); }

        ImgAttributes::new_for_artist(
            assets,
            &artist_image.content_hash,
            prefix
        )
    }

    pub fn for_artist_fluid(
        artist_image: &ProcArtistImage,
        prefix: Prefix
    ) -> ImgAttributes {
        let mut assets = Vec::with_capacity(4);

        assets.push(&artist_image.fluid_max_640);
        if let Some(asset) = &artist_image.fluid_max_960 { assets.push(asset); }
        if let Some(asset) = &artist_image.fluid_max_1280 { assets.push(asset); }

        ImgAttributes::new_for_artist(
            assets,
            &artist_image.content_hash,
            prefix
        )
    }

    pub fn for_cover_up_to_320(
        cover: &ProcCover,
        prefix: Prefix
    ) -> ImgAttributes {
        let assets = match &cover.max_320 {
            Some(max_320) => vec![&cover.max_160, max_320],
            None => vec![&cover.max_160]
        };

        ImgAttributes::new_for_cover(
            assets,
            &cover.content_hash,
            prefix
        )
    }

    pub fn for_cover_up_to_480(
        cover: &ProcCover,
        prefix: Prefix
    ) -> ImgAttributes {
        let assets = match &cover.max_320 {
            Some(max_320) => match &cover.max_480 {
                Some(max_480) => vec![&cover.max_160, max_320, max_480],
                None => vec![&cover.max_160, max_320]
            }
            None => vec![&cover.max_160]
        };

        ImgAttributes::new_for_cover(
            assets,
            &cover.content_hash,
            prefix
        )
    }

    pub fn for_cover_up_to_1280(
        cover: &ProcCover,
        prefix: Prefix
    ) -> ImgAttributes {
        let mut assets = Vec::with_capacity(4);

        assets.push(&cover.max_160);
        if let Some(asset) = &cover.max_320 { assets.push(asset); }
        if let Some(asset) = &cover.max_480 { assets.push(asset); }
        if let Some(asset) = &cover.max_800 { assets.push(asset); }
        if let Some(asset) = &cover.max_1280 { assets.push(asset); }

        ImgAttributes::new_for_cover(
            assets,
            &cover.content_hash,
            prefix
        )
    }

    /// Assets MUST be passed in ascending size. prefix must point to the
    /// artist directory.
    pub fn new_for_artist(
        assets_ascending_by_size: Vec<&ProcArtistImageAsset>,
        content_hash: &str,
        prefix: Prefix
    ) -> ImgAttributes {
        let mut src = String::new();
        let mut srcset = Vec::new();

        let mut asset_peek_iter = assets_ascending_by_size.iter().peekable();

        while let Some(asset) = asset_peek_iter.next() {
            let filename = artist_image_target_filename(asset, content_hash);
            let width = asset.width;

            srcset.push(format!("{prefix}{filename} {width}w"));

            if asset_peek_iter.peek().is_none() {
                src = format!("{prefix}{filename}");
            }
        }

        ImgAttributes {
            src,
            srcset: srcset.join(",")
        }
    }

    /// Assets MUST be passed in ascending size
    pub fn new_for_cover(
        assets_ascending_by_size: Vec<&ProcCoverAsset>,
        content_hash: &str,
        prefix: Prefix
    ) -> ImgAttributes {
        let mut src = String::new();
        let mut srcset = Vec::new();

        let mut asset_peek_iter = assets_ascending_by_size.iter().peekable();

        while let Some(asset) = asset_peek_iter.next() {
            let edge_size = asset.edge_size;
            let filename = cover_image_target_filename(asset, content_hash);
            srcset.push(format!("{prefix}{filename} {edge_size}w"));

            if asset_peek_iter.peek().is_none() {
                src = format!("{prefix}{filename}");
            }
        }

        ImgAttributes {
            src,
            srcset: srcset.join(",")
        }
    }
}
