// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    DownloadAccessBundle,
    ExtraDownloads,
    HtmlAndStripped,
    Link,
    PlatformIntegration,
    Presentation,
    ProcArchive,
    ProcCover,
    ProcExtra,
    ProcFeedImage,
    ProcFeeds,
    ProcPodcastMeta,
    ProcTheme,
    ProcTrack,
    ProcTrackOrder,
    Visibility
};

/// A preprocessed multitrack release (transformed from the original [Multitrack]).
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcMultitrack {
    pub archives: Vec<ProcArchive>,
    /// This stores only names, so to obtain full artist objects during
    /// rendering the artists need to be fetched from the site by matching
    /// their names against those of these artists. However, note that a full
    /// artist object only exists for those artists which have been
    /// explicitly defined (with their own directory and manifest), otherwise
    /// there really is just a name for an artist.
    pub artists: Vec<String>,
    pub asset_basename: String,
    pub copy_link: bool,
    pub cover: Option<ProcCover>,
    pub download_access: DownloadAccessBundle,
    pub embedding: bool,
    pub external_page: Option<String>,
    pub extra_downloads: ExtraDownloads,
    /// Additional files that are included in the download archive,
    /// such as additional images, liner notes, etc.
    pub extras: Vec<ProcExtra>,
    pub extras_label: Option<String>,
    pub feed_image: Option<ProcFeedImage>,
    pub feeds: ProcFeeds,
    pub homepage: bool,
    pub links: Vec<Link>,
    pub m3u: bool,
    pub more: Option<HtmlAndStripped>,
    pub more_label: Option<String>,
    pub order: ProcTrackOrder,
    pub permalink: String,
    pub platform_integration: PlatformIntegration,
    pub podcast: ProcPodcastMeta,
    pub presentation: Presentation,
    pub published: Option<DateTime<Utc>>,
    pub released: Option<NaiveDate>,
    pub source_path: String,
    pub synopsis: Option<String>,
    pub theme: ProcTheme,
    pub title: String,
    pub tracks: Vec<ProcTrack>,
    pub updated: Option<DateTime<Utc>>,
    pub visibility: Visibility
}

impl ProcMultitrack {
    /// Whether there is at least a single track that is not unlisted, has
    /// audio, and is allowed to be streamed. Used e.g. to determine whether
    /// we need a listen button on a multitrack page.
    pub fn any_streamable_audio(&self) -> bool {
        self.tracks
            .iter()
            .any(|track| track.public() && track.streamable())
    }

    /// Whether there is at least a single track that is not unlisted and has
    /// speed controls enabled
    pub fn any_speed_controls(&self) -> bool {
        self.tracks
            .iter()
            .any(|track| track.public() && track.speed_controls)
    }

    pub fn download_assets_available(&self) -> bool {
        !self.archives.is_empty() ||
        (self.extra_downloads.enabled() && !self.extras.is_empty())
    }

    pub fn featured(&self) -> bool {
        matches!(self.visibility, Visibility::Featured)
    }

    pub fn featured_tracks_in_track_order(&self) -> Vec<ProcTrack> {
        let mut featured_tracks = self.tracks
            .iter()
            .filter(|track| track.featured())
            .map(|track| track.clone())
            .collect::<Vec<ProcTrack>>();

        let (comparison, direction) = ProcTrack::track_order_comparison_and_direction(self.order);
        featured_tracks.sort_by(|a, b| comparison(a, b, direction));

        featured_tracks
    }

    pub fn longest_track_duration(&self) -> f32 {
        let mut longest_track_duration = 0.0;
        for track in &self.tracks {
            if let Some(track_audio) = &track.audio {
                if track_audio.duration > longest_track_duration {
                    longest_track_duration = track_audio.duration;
                }
            }
        }
        longest_track_duration
    }

    pub fn public(&self) -> bool {
        self.visibility.public()
    }

    pub fn public_tracks_unsorted(&self) -> Vec<ProcTrack> {
        self.tracks
            .iter()
            .filter(|track| track.public())
            .map(|track| track.clone())
            .collect::<Vec<ProcTrack>>()
    }

    pub fn public_tracks_in_feed_order(&self) -> Vec<ProcTrack> {
        let mut tracks = self.public_tracks_unsorted();
        tracks.sort_by(|a, b| ProcTrack::cmp_feed_criteria(a, b));
        tracks
    }

    pub fn public_tracks_in_track_order(&self) -> Vec<ProcTrack> {
        let mut public_tracks = self.public_tracks_unsorted();

        let (comparison, direction) = ProcTrack::track_order_comparison_and_direction(self.order);
        public_tracks.sort_by(|a, b| comparison(a, b, direction));

        public_tracks
    }

    /// Returns true if there is at least one track on this release on
    /// which the artist(s) differ from the other tracks.
    pub fn varying_track_artists(&self) -> bool {
        let mut track_iterator = self.tracks.iter();

        if let Some(first_track) = track_iterator.next() {
            while let Some(other_track) = track_iterator.next() {
                // Below we use a two-way check to ensure artists match
                // between the first track and another track. Although a
                // simpler check would handle 99% of cases, this more
                // elaborate check correctly handles rarer cases like an
                // artist appearing twice (not sensible and probably not
                // possible, but just in case) or artists being the same but
                // in different order.

                // Does any of the track artists on the first track NOT appear
                // on this subsequent other track?
                for first_track_artist in &first_track.artists {
                    if !other_track.artists
                        .iter()
                        .any(|other_track_artist| other_track_artist == first_track_artist) {
                        return true;
                    }
                }

                // Does any of the track artists on this subsequent other
                // track NOT appear on the first track? (inverse of above)
                for other_track_artist in &other_track.artists {
                    if !first_track.artists
                        .iter()
                        .any(|first_track_artist| first_track_artist == other_track_artist) {
                        return true;
                    }
                }
            }
        }

        false
    }

    pub fn unlisted(&self) -> bool {
        self.visibility.unlisted()
    }
}
