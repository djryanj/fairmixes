// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{IdleSubdir, SourceDir};

#[derive(Clone, Debug)]
pub struct InvalidDir {
    pub error: String,
    pub source_dir: SourceDir
}

#[derive(Clone, Debug)]
pub struct ValidDir {
    pub dirs: Vec<IdleSubdir>,
    pub source_dir: SourceDir
}

impl InvalidDir {
    pub fn dir_name(&self) -> &str {
        self.source_dir.last_component_unchecked()
    }

    pub fn new(
        error: String,
        source_dir: SourceDir
    ) -> InvalidDir {
        InvalidDir {
            error,
            source_dir
        }
    }
}

impl ValidDir {
    pub fn dir_name(&self) -> &str {
        self.source_dir.last_component_unchecked()
    }

    pub fn new(source_dir: SourceDir) -> ValidDir {
        ValidDir {
            dirs: Vec::new(),
            source_dir
        }
    }
}
