// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct V2File {
    /// Absolute on disk
    pub v1_canonical_path: PathBuf,
    /// Relative within the v2 site dir
    pub v2_site_path: PathBuf
}

impl V2File {
    pub fn new(
        v1_path: &Path,
        v2_site_path: impl Into<PathBuf>
    ) -> V2File {
        let v1_canonical_path = dunce::canonicalize(v1_path).unwrap();
        let v2_site_path = v2_site_path.into();

        V2File {
            v1_canonical_path,
            v2_site_path
        }
    }
}
