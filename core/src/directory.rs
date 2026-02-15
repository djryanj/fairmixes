// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use crate::{
    Artist,
    CatalogGroup,
    Release,
    ReleaseGroup,
    Track
};

/// Represents a directory on the file system inside the catalog directory.
/// This usually coincides with the directory containing either an artist,
/// release or track. Otherwise it's a "folder", a directory just used for
/// organizational purposes.
#[derive(Debug)]
pub enum CatalogSubdir {
    Artist(Arc<Artist>),
    /// An invalid state like artist.eno and release.eno manifests in the same
    /// directory, or catalog.eno outside of the root directory
    Invalid(String),
    /// No defaults or anything, just grouping
    Group(Arc<CatalogGroup>),
    Release(Arc<Release>),
    Track(Arc<Track>)
}

/// Directories that are (also recursively) nested within artist or track
/// directories are modeled as idle directories - they can at best be invalid
/// (e.g. because someone attempts to put a manifest in them), or otherwise
/// just valid but idle.
#[derive(Debug)]
pub enum IdleSubdir {
    /// An idle directory is invalid when it contains a manifest or audio
    /// files.
    Invalid(String),
    /// No defaults or anything, just grouping
    Valid(ValidDir)
}

#[derive(Debug)]
pub enum ReleaseSubdir {
    /// An idle directory is invalid when it contains a manifest or audio
    /// files.
    Group(Arc<ReleaseGroup>),
    Invalid(String),
    /// No defaults or anything, just grouping
    Track(Arc<Track>)
}

#[derive(Debug)]
pub struct ValidDir {
    pub dirs: Vec<IdleSubdir>
}

impl ValidDir {
    pub fn new() -> ValidDir {
        ValidDir {
            dirs: Vec::new()
        }
    }
}
