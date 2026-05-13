// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::SharedString;

use faircamp_core::{Origin, Scope};

use crate::{
    OriginData,
    OriginScope,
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
            Origin::Site => {
                source_path_string = SharedString::new();
                r#type = OriginType::Site;
            }
            Origin::SiteGroup(source_path) => {
                source_path_string = source_path.filesystem_relative().into();
                r#type = OriginType::SiteGroup;
            }
            Origin::TrackGroup(source_path) => {
                source_path_string = source_path.filesystem_relative().into();
                r#type = OriginType::TrackGroup;
            }
        }

        OriginData {
            source_path: source_path_string,
            r#type
        }
     }
}

impl From<&Scope> for OriginScope {
    fn from(origin_scope: &Scope) -> OriginScope {
        match origin_scope {
            Scope::Artist => OriginScope::Artist,
            Scope::Catalog => OriginScope::Catalog,
            Scope::Multitrack => OriginScope::Multitrack,
            // While site is a valid scope in the site manifest, these
            // settings by design do not propagate, and we don't need to
            // model them as "origin scope"
            Scope::Site => unreachable!(),
            Scope::Track => OriginScope::Track,
            Scope::Universal => OriginScope::Universal
        }
     }
}
