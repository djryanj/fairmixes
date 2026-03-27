// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

pub struct Context {
    pub build_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub exclude_patterns: Vec<String>,
    pub include_patterns: Vec<String>,
    pub site_dir: PathBuf
}

impl Context {
       pub fn new(
        build_dir: PathBuf,
        cache_dir: PathBuf,
        exclude_patterns: Vec<String>,
        include_patterns: Vec<String>,
        site_dir: PathBuf
    ) -> Context {
        Context {
            build_dir,
            cache_dir,
            exclude_patterns,
            include_patterns,
            site_dir
        }
    }
}
