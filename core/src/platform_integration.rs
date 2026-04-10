// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Various abstractions for integrating faircamp with platforms (e.g. mastodon
//! and commercial walled gardens) by way of Open Graph metadata for link
//! previews, automatic audio/video embeds in timelines, and so on.
//!
//! Reference documentation and specifications:
//! - https://ogp.me/
//! - https://developers.facebook.com/docs/sharing/webmasters/

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum PlatformIntegration {
    ContentEmbeds,
    Disabled,
    LinkPreviews
}

impl PlatformIntegration {
    pub const ALL_KEYS: [&'static str; 3] = [
        "content_embeds",
        "disabled",
        "link_previews"
    ];

    pub fn content_embeds(&self) -> bool {
        match self {
            PlatformIntegration::ContentEmbeds => true,
            PlatformIntegration::Disabled => false,
            PlatformIntegration::LinkPreviews => false
        }
    }

    pub fn enabled(&self) -> bool {
        match self {
            PlatformIntegration::ContentEmbeds => true,
            PlatformIntegration::Disabled => false,
            PlatformIntegration::LinkPreviews => true
        }
    }

    pub fn key(&self) -> &'static str {
        match self {
            PlatformIntegration::ContentEmbeds => "content_embeds",
            PlatformIntegration::Disabled => "disabled",
            PlatformIntegration::LinkPreviews => "link_previews"
        }
    }
}

impl Default for PlatformIntegration {
    fn default() -> PlatformIntegration {
        // TODO: User survey whether this should be ContentEmbeds? In any case
        // we first need to implement it before that can become a default.
        PlatformIntegration::LinkPreviews
    }
}

impl TryFrom<&str> for PlatformIntegration {
    type Error = ();

    fn try_from(key: &str) -> Result<PlatformIntegration, ()> {
        match key {
            "content_embeds" => Ok(PlatformIntegration::ContentEmbeds),
            "disabled" => Ok(PlatformIntegration::Disabled),
            "link_previews" => Ok(PlatformIntegration::LinkPreviews),
            _ => Err(())
        }
    }
}
