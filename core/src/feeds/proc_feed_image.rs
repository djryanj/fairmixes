// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{Context, FeedImageAsset};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcFeedImage {
    pub content_hash: String,
    pub description: Option<String>,
    pub edge_size: u32,
    pub path: PathBuf,
    pub size: u64
}

impl ProcFeedImage {
    pub fn from(
        content_hash: String,
        context: &Context,
        description: Option<String>,
        feed_image_asset: &FeedImageAsset
    ) -> ProcFeedImage {
        ProcFeedImage {
            content_hash,
            description,
            edge_size: feed_image_asset.edge_size,
            path: context.cache_dir.join(&feed_image_asset.filename),
            size: feed_image_asset.filesize_bytes,
        }
    }
}
