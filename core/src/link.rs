// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};
use url::Url;

/// Links support both full URLs (e.g. https://example.com) as well as anchor
/// references (e.g. #example) as their target
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Link {
    pub anchor: bool,
    pub label: String,
    pub target: String
}

impl Link {
    pub fn anchor(
        anchor: impl Into<String>,
        label: impl Into<String>
    ) -> Link {
        Link {
            anchor: true,
            label: label.into(),
            target: anchor.into()
        }
    }

    pub fn new(
        label: impl Into<String>,
        target: impl Into<String>
    ) -> Result<Link, String> {
        let target = target.into();

        if target.starts_with('#') {
            Ok(Link::anchor(target, label))
        } else {
            match Url::parse(&target) {
                Ok(_) => Ok(Link::url(label, target)),
                Err(err) => Err(err.to_string())
            }
        }
    }

    pub fn url(
        label: impl Into<String>,
        url: impl Into<String>
    ) -> Link {
        Link {
            anchor: false,
            label: label.into(),
            target: url.into()
        }
    }
}
