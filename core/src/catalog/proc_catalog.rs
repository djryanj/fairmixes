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
    ProcTheme,
    Visibility
};

/// A preprocessed catalog (transformed from the original [Catalog]).
#[derive(Debug, Deserialize, Serialize)]
pub struct ProcCatalog {
    pub copy_link: bool,
    pub external_page: Option<String>,
    pub feed_image: Option<ProcFeedImage>,
    pub feeds: ProcFeeds,
    pub homepage: bool,
    pub image: Option<ProcArtistImage>,
    pub links: Vec<Link>,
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
    pub updated: Option<DateTime<Utc>>,
    pub visibility: Visibility
}

impl ProcCatalog {
    pub fn featured(&self) -> bool {
        self.visibility.featured()
    }

    pub fn public(&self) -> bool {
        self.visibility.public()
    }
}
