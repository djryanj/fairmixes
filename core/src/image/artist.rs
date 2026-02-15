// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{DateTime, Utc};
use serde_derive::{Serialize, Deserialize};

use crate::{
    MutateStale,
    ReadStale
};

/// A single, resized version of the artist image.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ArtistAsset {
    /// This is the filename in cache, at build time we derive the filename
    /// using the target_filename() function.
    pub filename: String,
    pub filesize_bytes: u64,
    pub format: String,
    pub height: u32,
    pub width: u32
}

/// Represents multiple, differently sized versions of an artist image, for
/// display on different screen sizes. (Numbers refer to maximum width)
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ArtistAssets {
    pub fixed_max_320: ArtistAsset,
    pub fixed_max_480: Option<ArtistAsset>,
    pub fixed_max_640: Option<ArtistAsset>,
    pub fluid_max_640: ArtistAsset,
    pub fluid_max_960: Option<ArtistAsset>,
    pub fluid_max_1280: Option<ArtistAsset>,
    pub marked_stale: Option<DateTime<Utc>>
}

impl ArtistAssets {
    pub fn all(&self) -> Vec<&ArtistAsset> {
        let mut result = Vec::with_capacity(4);

        result.push(&self.fixed_max_320);
        if let Some(asset) = &self.fixed_max_480 { result.push(asset); }
        if let Some(asset) = &self.fixed_max_640 { result.push(asset); }
        result.push(&self.fluid_max_640);
        if let Some(asset) = &self.fluid_max_960 { result.push(asset); }
        if let Some(asset) = &self.fluid_max_1280 { result.push(asset); }

        result
    }
}

impl MutateStale for ArtistAssets {
    fn mark_stale(&mut self, timestamp: DateTime<Utc>) {
        if self.marked_stale.is_none() {
            self.marked_stale = Some(timestamp);
        }
    }

    fn unmark_stale(&mut self) {
        self.marked_stale = None;
    }
}

impl ReadStale for &ArtistAssets {
    fn marked_stale(&self) -> &Option<DateTime<Utc>> {
        &self.marked_stale
    }

    fn is_stale(&self) -> bool {
        self.marked_stale.is_some()
    }
}
