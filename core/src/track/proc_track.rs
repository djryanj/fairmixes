// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::{
    DownloadAccessBundle,
    ExtraDownloads,
    HtmlAndStripped,
    Link,
    PlatformIntegration,
    ProcAudio,
    ProcCover,
    ProcExtra,
    ProcMultitrack,
    ProcTheme,
    TrackNumber
};

/// A preprocessed track (transformed from the original [Track]).
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcTrack {
    pub artists: Vec<String>,
    pub asset_basename: String,
    pub audio: Option<ProcAudio>,
    pub copy_link: bool,
    pub cover: Option<ProcCover>,
    pub download_access: DownloadAccessBundle,
    pub embedding: bool,
    pub extra_downloads: ExtraDownloads,
    pub extras: Vec<ProcExtra>,
    pub extras_label: Option<String>,
    pub homepage: bool,
    pub links: Vec<Link>,
    pub local_page: bool,
    pub more: Option<HtmlAndStripped>,
    pub more_label: Option<String>,
    pub number: TrackNumber,
    pub number_formatted: String,
    pub permalink: String,
    pub platform_integration: PlatformIntegration,
    pub podcast_explicit: bool,
    pub released: Option<NaiveDate>,
    pub source_path: String,
    pub speed_controls: bool,
    pub synopsis: Option<String>,
    pub theme: ProcTheme,
    pub title: String,
    pub unlisted: bool
}

/// When we return a "flattened" track listing for an artist or for a catalog,
/// we sometimes need to know/access the multitrack for those tracks that were
/// taken from a multitrack, and this utility struct is used for it.
pub struct ProcTrackWithMultitrackContext<'a> {
    pub multitrack: Option<&'a ProcMultitrack>,
    pub track: &'a ProcTrack
}

impl ProcTrack {
    pub fn download_assets_available(&self) -> bool {
        self.audio
            .as_ref()
            .is_some_and(|audio|
                audio.assets.iter().any(|asset| asset.download)
            ) ||
        (self.extra_downloads.separate() && !self.extras.is_empty())
    }
}
