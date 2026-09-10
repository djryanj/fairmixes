// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use serde_derive::{Serialize, Deserialize};

use faircamp_util::ffs;
use faircamp_util::url_safe_base64;

use crate::{
    CacheOptimizer,
    Context,
    MutateStale,
    Processing,
    ProcessingMessageCategory,
    ReadStale,
    Reporter
};

#[derive(Debug)]
pub struct ProceduralCover {
    pub mutable: Mutex<ProceduralCoverMutable>,
    /// A hash computed from all aspects that are relevant for the generation
    /// of the procedural cover
    pub signature: u64
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProceduralCoverMutable {
    pub asset_120: ProceduralCoverAsset,
    pub asset_240: ProceduralCoverAsset,
    pub asset_480: ProceduralCoverAsset,
    pub asset_720: ProceduralCoverAsset,
    pub marked_stale: Option<DateTime<Utc>>
}

/// A single, resized version of a procedural cover image.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProceduralCoverAsset {
    pub filename: String,
    pub filesize_bytes: u64
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProceduralCoverSnapshot {
    pub mutable: ProceduralCoverMutable,
    /// A hash computed from all aspects that are relevant for the generation
    /// of the procedural cover
    pub signature: u64
}

impl ProceduralCover {
    pub fn new(
        mutable: ProceduralCoverMutable,
        signature: u64
    ) -> ProceduralCover {
        let mutable = Mutex::new(mutable);

        ProceduralCover {
            mutable,
            signature
        }
    }

    /// If all of the [ProceduralCover] was optimized away (i.e. deleted),
    /// this returns Ok(true) to indicate that it can/should be removed from
    /// the cache
    pub fn optimize<R: Reporter>(
        &self,
        cache_dir: &Path,
        optimizer: &CacheOptimizer,
        processing: &Processing<R>
    ) -> Result<bool, ffs::Error> {
        let mutable = self.mutable.lock().unwrap();

        if optimizer.obsolete(&*mutable) {
            let signature = self.signature;

            let message = format!("Removed cached procedural cover assets with signature {signature}.");
            processing.report(ProcessingMessageCategory::Cache, message);

            ffs::remove_file(cache_dir.join(&mutable.asset_120.filename))?;
            ffs::remove_file(cache_dir.join(&mutable.asset_240.filename))?;
            ffs::remove_file(cache_dir.join(&mutable.asset_480.filename))?;
            ffs::remove_file(cache_dir.join(&mutable.asset_720.filename))?;

            let snapshot_filename = ProceduralCoverSnapshot::filename(self.signature);
            let snapshot_path = cache_dir.join(snapshot_filename);

            ffs::remove_file(snapshot_path)?;

            Ok(true)
        } else {
            self
                .to_snapshot(mutable.clone())
                .persist(cache_dir)?;

            Ok(false)
        }
    }

    pub fn report_stale(
        &self,
        num_unused: &mut u32,
        unused_bytesize: &mut u64
    ) {
        let mutable = self.mutable.lock().unwrap();

        if (&*mutable).is_stale() {
            *num_unused += 1;
            *unused_bytesize += mutable.asset_120.filesize_bytes;
            *unused_bytesize += mutable.asset_240.filesize_bytes;
            *unused_bytesize += mutable.asset_480.filesize_bytes;
            *unused_bytesize += mutable.asset_720.filesize_bytes;
        }
    }

    pub fn to_snapshot(&self, mutable: ProceduralCoverMutable) -> ProceduralCoverSnapshot {
        let signature = self.signature;

        ProceduralCoverSnapshot {
            mutable,
            signature
        }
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

impl MutateStale for ProceduralCoverMutable {
    fn mark_stale(&mut self, timestamp: DateTime<Utc>) {
        if self.marked_stale.is_none() {
            self.marked_stale = Some(timestamp);
        }
    }

    fn unmark_stale(&mut self) {
        self.marked_stale = None;
    }
}

impl ReadStale for &ProceduralCoverMutable {
    fn marked_stale(&self) -> &Option<DateTime<Utc>> {
        &self.marked_stale
    }

    fn is_stale(&self) -> bool {
        self.marked_stale.is_some()
    }
}

impl ProceduralCoverSnapshot {
    /// Increase version on each change to the data layout of [ProceduralCover].
    /// This automatically informs the cache not to try to deserialize
    /// manifests that hold old, incompatible data.
    pub const EXTENSION: &'static str = ".procedural_cover1";

    pub fn deserialize(path: &Path) -> Option<ProceduralCoverSnapshot> {
        match fs::read(path) {
            Ok(bytes) => bincode::deserialize::<ProceduralCoverSnapshot>(&bytes).ok(),
            Err(_) => None
        }
    }

    pub fn filename(signature: u64) -> String {
        let extension = ProceduralCoverSnapshot::EXTENSION;
        let hash = url_safe_base64(signature);

        format!("{hash}{extension}")
    }

    pub fn into_procedural_cover(self) -> ProceduralCover {
        let mutable = self.mutable;
        let signature = self.signature;

        ProceduralCover::new(mutable, signature)
    }

    pub fn persist(&self, cache_dir: &Path) -> Result<(), ffs::Error> {
        let snapshot_filename = ProceduralCoverSnapshot::filename(self.signature);
        let snapshot_path = cache_dir.join(snapshot_filename);
        let serialized = bincode::serialize(self).unwrap();

        ffs::write(snapshot_path, serialized)
    }
}
