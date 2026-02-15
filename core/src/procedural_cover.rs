// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cell::{Ref, RefCell, RefMut};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use chrono::{DateTime, Utc};
use serde_derive::{Serialize, Deserialize};

use faircamp_util::url_safe_base64;

use crate::{
    Context,
    MutateStale,
    ReadStale
};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProceduralCover {
    pub asset_120: ProceduralCoverAsset,
    pub asset_240: ProceduralCoverAsset,
    pub asset_480: ProceduralCoverAsset,
    pub asset_720: ProceduralCoverAsset,
    pub marked_stale: Option<DateTime<Utc>>,
    /// This is a hash computed from all aspects that are relevant for the generation
    /// of the procedural cover, allowing us to retrieve the right archives with only
    /// 64 bits of space used.
    pub signature: u64
}

/// A single, resized version of a procedural cover image.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProceduralCoverAsset {
    pub filename: String,
    pub filesize_bytes: u64
}

#[derive(Clone, Debug)]
pub struct ProceduralCoverRc {
    pub procedural_cover: Rc<RefCell<ProceduralCover>>,
}

impl ProceduralCover {
    /// Increase version on each change to the data layout of [ProceduralCover].
    /// This automatically informs the cache not to try to deserialize
    /// manifests that hold old, incompatible data.
    pub const CACHE_SERIALIZATION_KEY: &'static str = "procedural_cover1";

    // pub fn new(filename: String) -> ProceduralCover {
    //     ProceduralCover {
    //         filename,
    //         hash: "TODO"
    //     }
    // }

    pub fn deserialize_cached(path: &Path) -> Option<ProceduralCover> {
        match fs::read(path) {
            Ok(bytes) => bincode::deserialize::<ProceduralCover>(&bytes).ok(),
            Err(_) => None
        }
    }

    pub fn manifest_path(&self, cache_dir: &Path) -> PathBuf {
        let manifest_filename = format!("{}.{}.bincode", url_safe_base64(self.signature), ProceduralCover::CACHE_SERIALIZATION_KEY);
        cache_dir.join(manifest_filename)
    }

    pub fn persist_to_cache(&self, cache_dir: &Path) {
        let manifest_path = self.manifest_path(cache_dir);
        let serialized = bincode::serialize(self).unwrap();
        fs::write(manifest_path, serialized).unwrap();
    }
}

impl MutateStale for ProceduralCover {
    fn mark_stale(&mut self, timestamp: DateTime<Utc>) {
        if self.marked_stale.is_none() {
            self.marked_stale = Some(timestamp);
        }
    }

    fn unmark_stale(&mut self) {
        self.marked_stale = None;
    }
}

impl ReadStale for &ProceduralCover {
    fn marked_stale(&self) -> &Option<DateTime<Utc>> {
        &self.marked_stale
    }

    fn is_stale(&self) -> bool {
        self.marked_stale.is_some()
    }
}

impl ProceduralCoverAsset {
    pub fn new(context: &Context, filename: String) -> ProceduralCoverAsset {
        let metadata = fs::metadata(context.cache_dir.join(&filename)).unwrap();

        ProceduralCoverAsset {
            filename,
            filesize_bytes: metadata.len()
        }
    }
}

impl ProceduralCoverRc {
    pub fn borrow(&self) -> Ref<'_, ProceduralCover> {
        self.procedural_cover.borrow()
    }

    pub fn borrow_mut(&self) -> RefMut<'_, ProceduralCover> {
        self.procedural_cover.borrow_mut()
    }

    pub fn new(procedural_cover: ProceduralCover) -> ProceduralCoverRc {
        ProceduralCoverRc {
            procedural_cover: Rc::new(RefCell::new(procedural_cover))
        }
    }
}
