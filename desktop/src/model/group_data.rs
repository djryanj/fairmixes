// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::SharedString;

use faircamp_core::SourcePath;

use crate::{GroupData, NavigationItemType};

impl GroupData {
    pub fn from(
        dir_name: &str,
        source_path: &SourcePath,
        r#type: NavigationItemType
    ) -> GroupData {
        let dir_name = SharedString::from(dir_name);
        let source_path = SharedString::from(&source_path.filesystem_relative());

        GroupData {
            // TODO: Potentially implement this for displaying present defaults
            // e.g. in the site tree
            defaults_count: 0,
            dir_name,
            source_path,
            r#type
        }
    }
}
