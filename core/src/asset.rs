// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;

use chrono::{DateTime, Utc};
use serde_derive::{Serialize, Deserialize};

use crate::{Context, MutateStale, ReadStale};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Asset {
    pub filename: String,
    pub filesize_bytes: u64,
    pub marked_stale: Option<DateTime<Utc>>
}

/// Whether an asset is created merely to be used as an intermediate resource
/// (e.g. processed audio (the `Intermediate`) that is subsequently included
/// into a zip-archive (the `Deliverable`) but not directly utilized anywhere
/// afterwards).
#[derive(PartialEq)]
pub enum AssetIntent {
    Deliverable,
    Intermediate
}

impl Asset {
    pub fn new(
        asset_intent: AssetIntent,
        build_invocation_time: DateTime<Utc>,
        context: &Context,
        filename: String
    ) -> Asset {
        let metadata = fs::metadata(context.cache_dir.join(&filename)).unwrap();

        Asset {
            filename,
            filesize_bytes: metadata.len(),
            marked_stale: match asset_intent {
                AssetIntent::Deliverable => None,
                AssetIntent::Intermediate => Some(build_invocation_time)
            }
        }
    }
}

impl MutateStale for Asset {
    fn mark_stale(&mut self, timestamp: DateTime<Utc>) {
        if self.marked_stale.is_none() {
            self.marked_stale = Some(timestamp);
        }
    }

    fn unmark_stale(&mut self) {
        self.marked_stale = None;
    }
}

impl ReadStale for Asset {
    fn marked_stale(&self) -> &Option<DateTime<Utc>> {
        &self.marked_stale
    }

    fn is_stale(&self) -> bool {
        self.marked_stale.is_some()
    }
}
