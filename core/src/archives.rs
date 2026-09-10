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
    Asset,
    AudioFormat,
    CacheOptimizer,
    MutateStale,
    Processing,
    ProcessingMessageCategory,
    ReadStale,
    Reporter
};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Archive {
    pub asset: Asset,
    pub format: AudioFormat
}

/// Downloadable zip archives for a release, including cover, tracks
/// and extras such as liner notes, graphics, etc.
#[derive(Debug)]
pub struct Archives {
    pub formats: Mutex<Vec<Archive>>,
    /// This is a hash computed from the entire dependency graph for archives
    /// of this release.
    pub signature: u64
}

#[derive(Deserialize, Serialize)]
pub struct ArchivesSnapshot {
    pub formats: Vec<Archive>,
    /// This is a hash computed from the entire dependency graph for archives
    /// of this release.
    pub signature: u64
}

impl Archive {
    pub fn new(
        asset: Asset,
        format: AudioFormat
    ) -> Archive {
        Archive {
            asset,
            format
        }
    }
}

impl Archives {
    pub fn mark_all_stale(&self, invocation_time: DateTime<Utc>) {
        let mut formats_mut = self.formats.lock().unwrap();

        for archive in formats_mut.iter_mut() {
            archive.asset.mark_stale(invocation_time);
        }
    }

    pub fn new(signature: u64) -> Archives {
        Archives {
            formats: Mutex::new(Vec::new()),
            signature
        }
    }

    /// If all of this [Archives] instance was optimized away (i.e. deleted),
    /// this returns Ok(true) to indicate that it can/should be removed from
    /// the cache
    pub fn optimize<R: Reporter>(
        &self,
        cache_dir: &Path,
        optimizer: &CacheOptimizer,
        processing: &Processing<R>
    ) -> Result<bool, ffs::Error> {
        let removed_formats;
        let retained_formats;

        {
            let mut formats = self.formats.lock().unwrap();

            removed_formats = formats
                .extract_if(.., |archive| optimizer.obsolete(&archive.asset))
                .collect::<Vec<Archive>>();

            retained_formats = formats.clone();
        }

        for archive in removed_formats {
            ffs::remove_file(cache_dir.join(&archive.asset.filename))?;

            let format = archive.format;
            let signature = self.signature;

            let message = format!("Removed cached archive ({format}) with signature {signature}.");
            processing.report(ProcessingMessageCategory::Cache, message);
        }

        if retained_formats.is_empty() {
            let snapshot_filename = ArchivesSnapshot::filename(self.signature);
            let snapshot_path = cache_dir.join(snapshot_filename);

            // A cache-backed handle for archives does not necessarily persist
            // itself to disk on creation (and might remain unused/empty
            // throughout a build), therefore there might be no snapshot to
            // remove
            if snapshot_path.exists() {
                ffs::remove_file(snapshot_path)?;
            }

            Ok(true)
        } else {
            self.to_snapshot(retained_formats).persist(cache_dir)?;

            Ok(false)
        }
    }

    pub fn report_stale(
        &self,
        num_unused: &mut u32,
        unused_bytesize: &mut u64
    ) {
        let formats = self.formats.lock().unwrap();

        for archive in formats.iter() {
            if archive.asset.is_stale() {
                *num_unused += 1;
                *unused_bytesize += archive.asset.filesize_bytes;
            }
        }
    }

    pub fn to_snapshot(&self, formats: Vec<Archive>) -> ArchivesSnapshot {
        let signature = self.signature;

        ArchivesSnapshot {
            formats,
            signature
        }
    }
}

impl ArchivesSnapshot {
    /// Increase version on each change to the data layout of [Archive].
    /// This automatically informs the cache not to try to deserialize
    /// manifests that hold old, incompatible data.
    pub const EXTENSION: &'static str = ".archives1";

    pub fn deserialize(path: &Path) -> Option<ArchivesSnapshot> {
        match fs::read(path) {
            Ok(bytes) => bincode::deserialize::<ArchivesSnapshot>(&bytes).ok(),
            Err(_) => None
        }
    }

    pub fn filename(signature: u64) -> String {
        let extension = ArchivesSnapshot::EXTENSION;
        let hash = url_safe_base64(signature);

        format!("{hash}{extension}")
    }

    pub fn into_archives(self) -> Archives {
        let formats = Mutex::new(self.formats);
        let signature = self.signature;

        Archives {
            formats,
            signature
        }
    }

    pub fn new(formats: Vec<Archive>, signature: u64) -> ArchivesSnapshot {
        ArchivesSnapshot {
            formats,
            signature
        }
    }

    pub fn persist(&self, cache_dir: &Path) -> Result<(), ffs::Error> {
        let filename = ArchivesSnapshot::filename(self.signature);
        let serialized = bincode::serialize(self).unwrap();

        ffs::write(cache_dir.join(filename), serialized)
    }
}
