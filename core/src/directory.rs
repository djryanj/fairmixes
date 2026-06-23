// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{
    Error,
    IdleSubdir,
    SiteCheck,
    SourcePath
};

#[derive(Clone, Debug)]
pub struct InvalidDir {
    pub error: String,
    pub source_path: SourcePath
}

#[derive(Clone, Debug)]
pub struct ValidDir {
    pub dirs: Vec<IdleSubdir>,
    pub source_path: SourcePath
}

impl InvalidDir {
    pub fn check(&self, site_check: &mut SiteCheck) {
        let error = Error::with_source_path(
            self.source_path.clone(),
            &self.error
        );

        site_check.error(error);
    }

    pub fn dir_name(&self) -> &str {
        self.source_path.final_dir_unchecked()
    }

    pub fn new(
        error: String,
        source_path: SourcePath
    ) -> InvalidDir {
        InvalidDir {
            error,
            source_path
        }
    }
}

impl ValidDir {
    pub fn dir_name(&self) -> &str {
        self.source_path.final_dir_unchecked()
    }

    pub fn new(source_path: SourcePath) -> ValidDir {
        ValidDir {
            dirs: Vec::new(),
            source_path
        }
    }
}
