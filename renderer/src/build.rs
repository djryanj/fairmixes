// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::path::Path;

use chrono::{DateTime, Utc};

use faircamp_core::Locale;
use faircamp_util::format_bytes;

use crate::AssetHashes;

pub struct Build<'a> {
    pub asset_hashes: AssetHashes,
    pub dir: &'a Path,
    pub invocation_time: DateTime<Utc>,
    pub locale: Locale,
    reserved_filenames: HashSet<String>,
    pub stats: Stats,
    pub theming_widget: bool,
    pub warnings: usize
}

pub struct Stats {
    bytes_used_archives: u64,
    bytes_used_extras: u64,
    bytes_used_images: u64,
    bytes_used_tracks: u64,
    num_archives: u32,
    num_extras: u32,
    num_images: u32,
    num_tracks: u32
}

impl<'a> Build<'a> {
    pub fn new(
        dir: &'a Path,
        invocation_time: DateTime<Utc>,
        locale: Locale,
        theming_widget: bool
    ) -> Build<'a> {
        Build {
            asset_hashes: AssetHashes::new(),
            dir,
            invocation_time,
            locale,
            reserved_filenames: HashSet::new(),
            stats: Stats::new(),
            theming_widget,
            warnings: 0
        }
    }

    /// We use this to track directory and file names we write to the build.
    /// Currently this is used solely to track files at the root directory of
    /// the build (catalog-level). Principal use for this is to detect and
    /// report filename collisions of user-supplied assets with our own
    /// written files. In the future could also be used to track files at
    /// release/track/.etc. level (using e.g. relative build directory paths).
    pub fn reserve_filename(&mut self, filename: impl Into<String>) -> bool {
        self.reserved_filenames.insert(filename.into())
    }

    pub fn warning(&mut self, message: String) {
        eprintln!("{}", &message);
        self.warnings += 1;
    }
}

impl Stats {
    pub fn add_archive(&mut self, filesize_bytes: u64) {
        self.bytes_used_archives += filesize_bytes;
        self.num_archives += 1;
    }

    pub fn add_extra(&mut self, filesize_bytes: u64) {
        self.bytes_used_extras += filesize_bytes;
        self.num_extras += 1;
    }

    pub fn add_image(&mut self, filesize_bytes: u64) {
        self.bytes_used_images += filesize_bytes;
        self.num_images += 1;
    }

    pub fn add_track(&mut self, filesize_bytes: u64) {
        self.bytes_used_tracks += filesize_bytes;
        self.num_tracks += 1;
    }

    pub fn new() -> Stats {
        Stats {
            bytes_used_archives: 0,
            bytes_used_extras: 0,
            bytes_used_images: 0,
            bytes_used_tracks: 0,
            num_archives: 0,
            num_extras: 0,
            num_images: 0,
            num_tracks: 0
        }
    }

    pub fn to_string(&self) -> String {
        format!(
            "{num_archives} archives ({bytes_used_archives}), {num_tracks} tracks ({bytes_used_tracks}), {num_images} images ({bytes_used_images}) and {num_extras} extras ({bytes_used_extras}) written",
            num_archives = self.num_archives,
            num_extras = self.num_extras,
            num_images = self.num_images,
            num_tracks = self.num_tracks,
            bytes_used_archives = format_bytes(self.bytes_used_archives),
            bytes_used_extras = format_bytes(self.bytes_used_extras),
            bytes_used_images = format_bytes(self.bytes_used_images),
            bytes_used_tracks = format_bytes(self.bytes_used_tracks)
        )
    }
}
