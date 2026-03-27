// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::SharedString;

use faircamp_core::Origin;

use crate::{
    OriginData,
    OriginType
};

impl OriginData {
    pub fn from_system_default() -> OriginData {
        OriginData {
            source_path: SharedString::new(),
            r#type: OriginType::SystemDefault
        }
    }

    pub fn from_tag() -> OriginData {
        OriginData {
            source_path: SharedString::new(),
            r#type: OriginType::TagMeta
        }
    }
}

impl From<&Origin> for OriginData {
    fn from(origin: &Origin) -> OriginData {
        let source_path_string;
        let r#type;

        match origin {
            Origin::Multitrack(source_path) => {
                source_path_string = source_path.filesystem_relative().into();
                r#type = OriginType::Multitrack;
            }
            Origin::MultitrackGroup(source_path) => {
                source_path_string = source_path.filesystem_relative().into();
                r#type = OriginType::MultitrackGroup;
            }
            Origin::Site => {
                source_path_string = SharedString::new();
                r#type = OriginType::Site;
            }
            Origin::SiteGroup(source_path) => {
                source_path_string = source_path.filesystem_relative().into();
                r#type = OriginType::SiteGroup;
            }
        }

        OriginData {
            source_path: source_path_string,
            r#type
        }
     }
}
