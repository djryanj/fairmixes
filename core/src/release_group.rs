// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{
    DownloadAccess,
    DownloadFormat,
    ExtraDownloads,
    Feeds,
    Origin,
    PodcastPropagatingThrough,
    Price,
    Propagation,
    PropagatingThrough,
    ReleaseSubdir,
    StreamingQuality,
    TagAgenda,
    ThemePropagatingThrough,
    TrackNumbering
};

#[derive(Debug)]
pub struct ReleaseGroup {
    pub copy_link: PropagatingThrough<bool>,
    pub dirs: Vec<ReleaseSubdir>,
    pub download_codes: PropagatingThrough<Vec<String>>,
    pub embedding: PropagatingThrough<bool>,
    pub feeds: PropagatingThrough<Feeds>,
    pub m3u: PropagatingThrough<bool>,
    pub manifest_errors: Vec<String>,
    pub more_label: PropagatingThrough<Option<String>>,
    pub opengraph: PropagatingThrough<bool>,
    pub payment_info: PropagatingThrough<Option<String>>,
    // TODO: The release options don't make sense on a ReleaseGroup,
    // as we are already past the release level anyway. However: That
    // will require additional type differentiation! (CatalogPropagation/ReleasePropagation)
    // Later update: There might be one case for this after all, e.g. for setting the
    // "album title" (for the tag that we write) for an audio file for a stand-alone track.
    // (as in: The track title might not be the album title for a stand-alone track ...
    // although that is not necessarily something we need to cover of course)
    pub podcast: PodcastPropagatingThrough,
    pub release_download_access: PropagatingThrough<DownloadAccess>,
    pub release_download_formats: PropagatingThrough<Vec<DownloadFormat>>,
    pub release_extra_downloads: PropagatingThrough<ExtraDownloads>,
    pub release_price: PropagatingThrough<Price>,
    pub speed_controls: PropagatingThrough<bool>,
    pub streaming_quality: PropagatingThrough<StreamingQuality>,
    pub tag_agenda: PropagatingThrough<TagAgenda>,
    pub theme: ThemePropagatingThrough,
    pub track_download_access: PropagatingThrough<DownloadAccess>,
    pub track_download_formats: PropagatingThrough<Vec<DownloadFormat>>,
    pub track_extra_downloads: PropagatingThrough<bool>,
    pub track_price: PropagatingThrough<Price>,
    pub track_numbering: PropagatingThrough<TrackNumbering>,
    pub unlock_info: PropagatingThrough<Option<String>>
}

impl ReleaseGroup {
    pub fn new(propagation: Propagation) -> ReleaseGroup {
        ReleaseGroup {
            copy_link: propagation.copy_link.into(),
            dirs: Vec::new(),
            download_codes: propagation.download_codes.into(),
            embedding: propagation.embedding.into(),
            feeds: propagation.feeds.into(),
            m3u: propagation.m3u.into(),
            manifest_errors: Vec::new(),
            more_label: propagation.more_label.into(),
            opengraph: propagation.opengraph.into(),
            payment_info: propagation.payment_info.into(),
            podcast: propagation.podcast.into(),
            release_download_access: propagation.release_download_access.into(),
            release_download_formats: propagation.release_download_formats.into(),
            release_extra_downloads: propagation.release_extra_downloads.into(),
            release_price: propagation.release_price.into(),
            speed_controls: propagation.speed_controls.into(),
            streaming_quality: propagation.streaming_quality.into(),
            tag_agenda: propagation.tag_agenda.into(),
            theme: propagation.theme.into(),
            track_download_access: propagation.track_download_access.into(),
            track_download_formats: propagation.track_download_formats.into(),
            track_extra_downloads: propagation.track_extra_downloads.into(),
            track_price: propagation.track_price.into(),
            track_numbering: propagation.track_numbering.into(),
            unlock_info: propagation.unlock_info.into()
        }
    }

    pub fn propagate(&self, origin: &Origin) -> Propagation {
        Propagation {
            copy_link: self.copy_link.propagate(origin),
            download_codes: self.download_codes.propagate(origin),
            embedding: self.embedding.propagate(origin),
            feeds: self.feeds.propagate(origin),
            m3u: self.m3u.propagate(origin),
            more_label: self.more_label.propagate(origin),
            opengraph: self.opengraph.propagate(origin),
            payment_info: self.payment_info.propagate(origin),
            podcast: self.podcast.propagate(origin),
            release_download_access: self.release_download_access.propagate(origin),
            release_download_formats: self.release_download_formats.propagate(origin),
            release_extra_downloads: self.release_extra_downloads.propagate(origin),
            release_price: self.release_price.propagate(origin),
            speed_controls: self.speed_controls.propagate(origin),
            streaming_quality: self.streaming_quality.propagate(origin),
            tag_agenda: self.tag_agenda.propagate(origin),
            theme: self.theme.propagate(origin),
            track_download_access: self.track_download_access.propagate(origin),
            track_download_formats: self.track_download_formats.propagate(origin),
            track_extra_downloads: self.track_extra_downloads.propagate(origin),
            track_price: self.track_price.propagate(origin),
            track_numbering: self.track_numbering.propagate(origin),
            unlock_info: self.unlock_info.propagate(origin)
        }
    }
}
