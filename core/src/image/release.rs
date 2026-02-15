// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{DateTime, Utc};
use serde_derive::{Serialize, Deserialize};

use crate::{
    MutateStale,
    ReadStale
};

/// A single, resized version of the cover image.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CoverAsset {
    /// Represents both height and width (covers have a square aspect ratio)
    pub edge_size: u32,
    pub filename: String,
    pub filesize_bytes: u64
}

/// Represents multiple, differently sized versions of a cover image, for
/// display on different screen sizes and for inclusion in the release
/// archive. (Numbers refer to the square edge size, both height and width)
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CoverAssets {
    pub marked_stale: Option<DateTime<Utc>>,
    pub max_160: CoverAsset,
    pub max_320: Option<CoverAsset>,
    pub max_480: Option<CoverAsset>,
    pub max_800: Option<CoverAsset>,
    pub max_1280: Option<CoverAsset>
}

impl CoverAsset {
    /// The filename of this asset as we are writing it to the release/track
    /// directory at build time, e.g. something like "cover_480.jpg"
    /// or "cover_240.jpg".
    pub fn target_filename(&self) -> String {
        let edge_size = self.edge_size;

        format!("cover_{edge_size}.jpg")
    }
}

impl CoverAssets {
    pub fn all(&self) -> Vec<&CoverAsset> {
        let mut result = Vec::with_capacity(4);

        result.push(&self.max_160);
        if let Some(asset) = &self.max_320 { result.push(asset); }
        if let Some(asset) = &self.max_480 { result.push(asset); }
        if let Some(asset) = &self.max_800 { result.push(asset); }
        if let Some(asset) = &self.max_1280 { result.push(asset); }

        result
    }

    pub fn largest(&self) -> &CoverAsset {
        if let Some(max_1280) = &self.max_1280 {
            max_1280
        } else if let Some(max_800) = &self.max_800 {
            max_800
        } else if let Some(max_480) = &self.max_480 {
            max_480
        } else if let Some(max_320) = &self.max_320 {
            max_320
        } else {
            &self.max_160
        }
    }
}

impl MutateStale for CoverAssets {
    fn mark_stale(&mut self, timestamp: DateTime<Utc>) {
        if self.marked_stale.is_none() {
            self.marked_stale = Some(timestamp);
        }
    }

    fn unmark_stale(&mut self) {
        self.marked_stale = None;
    }
}

impl ReadStale for &CoverAssets {
    fn marked_stale(&self) -> &Option<DateTime<Utc>> {
        &self.marked_stale
    }

    fn is_stale(&self) -> bool {
        self.marked_stale.is_some()
    }
}
