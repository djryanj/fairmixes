// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;

use chrono::{DateTime, Utc};
use serde_derive::{Serialize, Deserialize};

use crate::{
    Context,
    MutateStale,
    ReadStale
};

/// A single, resized version of an image for usage in feeds.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct FeedImageAsset {
    /// Represents both height and width (feed images have a square aspect ratio)
    pub edge_size: u32,
    /// This is the filename in cache
    pub filename: String,
    pub filesize_bytes: u64,
    pub marked_stale: Option<DateTime<Utc>>
}

impl FeedImageAsset {
    pub fn new(
        context: &Context,
        edge_size: u32,
        filename: String
    ) -> FeedImageAsset {
        let metadata = fs::metadata(context.cache_dir.join(&filename)).unwrap();

        FeedImageAsset {
            edge_size,
            filename,
            filesize_bytes: metadata.len(),
            marked_stale: None
        }
    }
}

impl MutateStale for FeedImageAsset {
    fn mark_stale(&mut self, timestamp: DateTime<Utc>) {
        if self.marked_stale.is_none() {
            self.marked_stale = Some(timestamp);
        }
    }

    fn unmark_stale(&mut self) {
        self.marked_stale = None;
    }
}

impl ReadStale for &FeedImageAsset {
    fn marked_stale(&self) -> &Option<DateTime<Utc>> {
        &self.marked_stale
    }

    fn is_stale(&self) -> bool {
        self.marked_stale.is_some()
    }
}
