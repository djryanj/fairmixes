// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

pub struct Context {
    pub build_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub site_dir: PathBuf
}

impl Context {
       pub fn new(
        build_dir: PathBuf,
        cache_dir: PathBuf,
        site_dir: PathBuf
    ) -> Context {
        Context {
            build_dir,
            cache_dir,
            site_dir
        }
    }
}
