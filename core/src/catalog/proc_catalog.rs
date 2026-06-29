// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    HtmlAndStripped,
    Link,
    PlatformIntegration,
    ProcArtistImage,
    ProcFeedImage,
    ProcFeeds,
    ProcPodcastMeta,
    ProcTheme
};

/// A preprocessed catalog (transformed from the original [Catalog]).
#[derive(Debug, Deserialize, Serialize)]
pub struct ProcCatalog {
    pub copy_link: bool,
    pub discoverable: bool,
    pub external_page: Option<String>,
    pub feed_image: Option<ProcFeedImage>,
    pub feeds: ProcFeeds,
    pub homepage: bool,
    pub image: Option<ProcArtistImage>,
    pub links: Vec<Link>,
    pub local_page: bool,
    pub m3u: bool,
    pub more: Option<HtmlAndStripped>,
    pub more_label: Option<String>,
    pub permalink: String,
    pub platform_integration: PlatformIntegration,
    pub podcast: ProcPodcastMeta,
    pub published: Option<DateTime<Utc>>,
    pub source_path: String,
    pub synopsis: Option<String>,
    pub theme: ProcTheme,
    pub title: String,
    pub unlisted: bool,
    pub updated: Option<DateTime<Utc>>
}

impl ProcCatalog {
    /// Whether the catalog is non-unlisted, discoverable and has a local page
    /// that can be linked to
    pub fn discoverable(&self) -> bool {
        !self.unlisted && self.discoverable && self.local_page
    }
}
