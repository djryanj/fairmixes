// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::InvalidDir;

use crate::InvalidDirData;

impl From<&InvalidDir> for InvalidDirData {
    fn from(invalid_dir: &InvalidDir) -> InvalidDirData {
        let dir_name = invalid_dir.dir_name().into();
        let error = (&invalid_dir.error).into();

        InvalidDirData {
            dir_name,
            error
        }
    }
}
