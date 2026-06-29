// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Ordering;
use std::path::Path;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use faircamp_util::naive_date_to_utc_date_time;

use crate::{
    Asc,
    Comparison,
    Desc,
    DownloadAccessBundle,
    ExtraDownloads,
    HtmlAndStripped,
    Link,
    Multitrack,
    PlatformIntegration,
    Presentation,
    ProcAudio,
    ProcCover,
    ProcExtra,
    ProcMultitrack,
    ProcTheme,
    SortDirection,
    TrackOrder
};

/// A preprocessed track (transformed from the original [Track]).
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcTrack {
    pub artists: Vec<String>,
    pub asset_basename: String,
    pub audio: Option<ProcAudio>,
    pub copy_link: bool,
    pub cover: Option<ProcCover>,
    pub discoverable: bool,
    pub download_access: DownloadAccessBundle,
    pub embedding: bool,
    pub external_page: Option<String>,
    pub extra_downloads: ExtraDownloads,
    pub extras: Vec<ProcExtra>,
    pub extras_label: Option<String>,
    pub homepage: bool,
    pub links: Vec<Link>,
    pub local_page: bool,
    pub more: Option<HtmlAndStripped>,
    pub more_label: Option<String>,
    pub number: Option<ProcTrackNumber>,
    pub permalink: String,
    pub platform_integration: PlatformIntegration,
    pub podcast_explicit: bool,
    pub published: Option<DateTime<Utc>>,
    pub released: Option<NaiveDate>,
    pub source_path: String,
    pub speed_controls: bool,
    pub synopsis: Option<String>,
    pub theme: ProcTheme,
    pub title: String,
    pub unlisted: bool,
    pub updated: Option<DateTime<Utc>>
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcTrackNumber {
    pub formatted: String,
    pub raw: u32
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub enum ProcTrackOrder {
    FileNameAsc,
    FileNameDesc,
    PublishedAsc,
    PublishedDesc,
    ReleasedAsc,
    ReleasedDesc,
    SourcePathAsc,
    SourcePathDesc,
    TitleAsc,
    TitleDesc,
    TrackNumberAsc,
    TrackNumberDesc,
    UpdatedAsc,
    UpdatedDesc
}

/// When we return a "flattened" track listing for an artist or for a catalog,
/// we sometimes need to know/access the multitrack for those tracks that were
/// taken from a multitrack, and this utility struct is used for it.
pub struct ProcTrackWithMultitrackContext<'a> {
    pub multitrack: Option<&'a ProcMultitrack>,
    pub track: &'a ProcTrack
}

impl ProcTrack {
    /// Compare by publication or release date/times found on the tracks,
    /// falling back to title comparisons as an arbitrary but comprehensible
    /// stabilization criterion. Tracks with available date criteria are
    /// sorted to the top.
    ///
    /// There is only one valid direction in which feed entries should be
    /// sorted – ascending by publication date – consequently this function
    /// does not have parametrization for the sort direction.
    pub fn cmp_feed_criteria(
        a: &ProcTrack,
        b: &ProcTrack
    ) -> Ordering {
        // Below we try to collect date/time criteria that we consider
        // reasonably comparable, ordered by this preference:
        // 1. When the track was published
        // 2. When the track was released

        let a_date_criterion = a.published.as_ref().copied()
            .or_else(|| a.released.map(naive_date_to_utc_date_time));
        let b_date_criterion = b.published.as_ref().copied()
            .or_else(|| b.released.map(naive_date_to_utc_date_time));

        // If both have a usable date/time property compare that, if only one
        // has a usable date/time property sort it to the top, otherwise
        // compare track titles
        match (a_date_criterion, b_date_criterion) {
            (Some(a_date_criterion), Some(b_date_criterion)) => {
                a_date_criterion.cmp(&b_date_criterion)
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => a.title.cmp(&b.title)
        }
    }

    /// Sorts by audio file name or dir name for tracks that have none
    pub fn cmp_file_name(
        a: &ProcTrack,
        b: &ProcTrack,
        direction: SortDirection
    ) -> Ordering {
        let a_file_name = Path::new(&a.source_path).file_name().unwrap();
        let b_file_name = Path::new(&b.source_path).file_name().unwrap();

        let ordering = a_file_name.cmp(&b_file_name);
        direction.orient(ordering)
    }

    /// Tracks without track number are sorted to the bottom, regardless of
    /// sort direction, title sort is applied as a fallback to stabilize
    /// order.
    pub fn cmp_number_then_title(
        a: &ProcTrack,
        b: &ProcTrack,
        direction: SortDirection
    ) -> Ordering {
        match (&a.number, &b.number) {
            (Some(a_number), Some(b_number)) => {
                let ordering = a_number.raw.cmp(&b_number.raw);
                direction.orient(ordering)
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => ProcTrack::cmp_title(a, b, direction)
        }
    }

    /// Tracks without publication date are sorted to the bottom, regardless of
    /// sort direction, title sort is applied as a fallback to stabilize
    /// order.
    pub fn cmp_published_then_title(
        a: &ProcTrack,
        b: &ProcTrack,
        direction: SortDirection
    ) -> Ordering {
        match (&a.published, &b.published) {
            (Some(a_published), Some(b_published)) => {
                let ordering = a_published.cmp(&b_published);
                direction.orient(ordering)
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => ProcTrack::cmp_title(a, b, direction)
        }
    }

    /// Tracks without release date are sorted to the bottom, regardless of sort
    /// direction, title sort is applied as a fallback to stabilize order.
    pub fn cmp_released_then_title(
        a: &ProcTrack,
        b: &ProcTrack,
        direction: SortDirection
    ) -> Ordering {
        match (&a.released, &b.released) {
            (Some(a_released), Some(b_released)) => {
                let ordering = a_released.cmp(&b_released);
                direction.orient(ordering)
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => ProcTrack::cmp_title(a, b, direction)
        }
    }

    pub fn cmp_source_path(
        a: &ProcTrack,
        b: &ProcTrack,
        direction: SortDirection
    ) -> Ordering {
        let ordering = a.source_path.cmp(&b.source_path);
        direction.orient(ordering)
    }

    pub fn cmp_title(
        a: &ProcTrack,
        b: &ProcTrack,
        direction: SortDirection
    ) -> Ordering {
        let ordering = a.title.cmp(&b.title);
        direction.orient(ordering)
    }

    /// Tracks without update or publication date/time are sorted to the
    /// bottom, regardless of sort direction, title sort is applied as a
    /// fallback to stabilize order.
    pub fn cmp_updated_or_published_then_title(
        a: &ProcTrack,
        b: &ProcTrack,
        direction: SortDirection
    ) -> Ordering {
        let a_date_criterion = a.updated
            .as_ref()
            .copied()
            .or(a.published);

        let b_date_criterion = b.updated
            .as_ref()
            .copied()
            .or(b.published);

        match (a_date_criterion, b_date_criterion) {
            (Some(a_date_criterion), Some(b_date_criterion)) => {
                let ordering = a_date_criterion.cmp(&b_date_criterion);
                direction.orient(ordering)
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => ProcTrack::cmp_title(a, b, direction)
        }
    }

    /// Whether the track is non-unlisted, discoverable and has a local page
    /// that can be linked to
    pub fn discoverable(&self) -> bool {
        !self.unlisted && self.discoverable && self.local_page
    }

    pub fn download_assets_available(&self) -> bool {
        self.audio
            .as_ref()
            .is_some_and(|audio|
                audio.assets.iter().any(|asset| asset.download)
            ) ||
        (self.extra_downloads.separate() && !self.extras.is_empty())
    }

    /// Whether there is audio and whether it may be streamed
    pub fn streamable(&self) -> bool {
        self.audio
            .as_ref()
            .is_some_and(|track_audio| track_audio.streamable)
    }

    /// Returns a comparison function and sort direction according to the
    /// passed [ProcTrackOrder]
    pub fn track_order_comparison_and_direction(
        order: ProcTrackOrder
    ) -> (Comparison<ProcTrack>, SortDirection) {
        match order {
            ProcTrackOrder::FileNameAsc => (ProcTrack::cmp_file_name, Asc),
            ProcTrackOrder::FileNameDesc => (ProcTrack::cmp_file_name, Desc),
            ProcTrackOrder::PublishedAsc => (ProcTrack::cmp_published_then_title, Asc),
            ProcTrackOrder::PublishedDesc => (ProcTrack::cmp_published_then_title, Desc),
            ProcTrackOrder::ReleasedAsc => (ProcTrack::cmp_released_then_title, Asc),
            ProcTrackOrder::ReleasedDesc => (ProcTrack::cmp_released_then_title, Desc),
            ProcTrackOrder::SourcePathAsc => (ProcTrack::cmp_source_path, Asc),
            ProcTrackOrder::SourcePathDesc => (ProcTrack::cmp_source_path, Desc),
            ProcTrackOrder::TitleAsc => (ProcTrack::cmp_title, Asc),
            ProcTrackOrder::TitleDesc => (ProcTrack::cmp_title, Desc),
            ProcTrackOrder::TrackNumberAsc => (ProcTrack::cmp_number_then_title, Asc),
            ProcTrackOrder::TrackNumberDesc => (ProcTrack::cmp_number_then_title, Desc),
            ProcTrackOrder::UpdatedAsc => (ProcTrack::cmp_updated_or_published_then_title, Asc),
            ProcTrackOrder::UpdatedDesc => (ProcTrack::cmp_updated_or_published_then_title, Desc)
        }
    }
}

impl ProcTrackOrder {
    /// Force ascending order while keeping the general order criterion
    pub fn asc(&self) -> ProcTrackOrder {
        match self {
            ProcTrackOrder::FileNameAsc => ProcTrackOrder::FileNameAsc,
            ProcTrackOrder::FileNameDesc => ProcTrackOrder::FileNameAsc,
            ProcTrackOrder::PublishedAsc => ProcTrackOrder::PublishedAsc,
            ProcTrackOrder::PublishedDesc => ProcTrackOrder::PublishedAsc,
            ProcTrackOrder::ReleasedAsc => ProcTrackOrder::ReleasedAsc,
            ProcTrackOrder::ReleasedDesc => ProcTrackOrder::ReleasedAsc,
            ProcTrackOrder::SourcePathAsc => ProcTrackOrder::SourcePathAsc,
            ProcTrackOrder::SourcePathDesc => ProcTrackOrder::SourcePathAsc,
            ProcTrackOrder::TitleAsc => ProcTrackOrder::TitleAsc,
            ProcTrackOrder::TitleDesc => ProcTrackOrder::TitleAsc,
            ProcTrackOrder::TrackNumberAsc => ProcTrackOrder::TrackNumberAsc,
            ProcTrackOrder::TrackNumberDesc => ProcTrackOrder::TrackNumberAsc,
            ProcTrackOrder::UpdatedAsc => ProcTrackOrder::UpdatedAsc,
            ProcTrackOrder::UpdatedDesc => ProcTrackOrder::UpdatedAsc
        }
    }

    /// Resolve the multitrack's order to the final presentational order. For
    /// an already explicitly, user-configured, concrete order this is just a
    /// simple mapping. For automatic mapping we apply a heuristic that
    /// analyzes available order criteria and picks the one that seems
    /// implied (e.g. if almost all tracks have a track number, we use that
    /// for sorting as it's probably what the user wants).
    pub fn new(multitrack: &Multitrack) -> ProcTrackOrder {
        match multitrack.order() {
            TrackOrder::Auto => {
                let public_tracks = multitrack.public_tracks_unsorted();

                let tracks_with_number = public_tracks
                    .iter()
                    .filter(|track| track.number().is_some())
                    .count();

                let tracks_with_release_date = public_tracks
                    .iter()
                    .filter(|track| track.released().is_some())
                    .count();

                let tracks_with_number_ratio = tracks_with_number as f32 / public_tracks.len() as f32;
                let tracks_with_release_date_ratio = tracks_with_release_date as f32 / public_tracks.len() as f32;

                // Our arbitrary treshold for when we consider the provision
                // of certain metadata to carry intent. E.g.: If more than
                // 60% (threshold ratio of 0.6) of the tracks have a track
                // number, we assume that the intent is for these tracks to
                // be ordered by number (unless there are more tracks with a
                // release date). And vice versa for tracks with release
                // dates.
                const INTENTIONALITY_THRESHOLD_RATIO: f32 = 0.6;

                // Automatic ordering is based on the criterion which is
                // available on a larger number of tracks – either track
                // numbers or release dates
                if tracks_with_number_ratio > tracks_with_release_date_ratio {
                    if tracks_with_number_ratio > INTENTIONALITY_THRESHOLD_RATIO {
                        match multitrack.presentation() {
                            Presentation::Album => ProcTrackOrder::TrackNumberAsc,
                            Presentation::Podcast => ProcTrackOrder::TrackNumberDesc
                        }
                    } else {
                        ProcTrackOrder::SourcePathAsc
                    }
                } else {
                    if tracks_with_release_date_ratio > INTENTIONALITY_THRESHOLD_RATIO {
                        match multitrack.presentation() {
                            Presentation::Album => ProcTrackOrder::ReleasedAsc,
                            Presentation::Podcast => ProcTrackOrder::ReleasedDesc
                        }
                    } else {
                        ProcTrackOrder::SourcePathAsc
                    }
                }
            }
            TrackOrder::FileNameAsc => ProcTrackOrder::FileNameAsc,
            TrackOrder::FileNameDesc => ProcTrackOrder::FileNameDesc,
            TrackOrder::PublishedAsc => ProcTrackOrder::PublishedAsc,
            TrackOrder::PublishedDesc => ProcTrackOrder::PublishedDesc,
            TrackOrder::ReleasedAsc => ProcTrackOrder::ReleasedAsc,
            TrackOrder::ReleasedDesc => ProcTrackOrder::ReleasedDesc,
            TrackOrder::SourcePathAsc => ProcTrackOrder::SourcePathAsc,
            TrackOrder::SourcePathDesc => ProcTrackOrder::SourcePathDesc,
            TrackOrder::TitleAsc => ProcTrackOrder::TitleAsc,
            TrackOrder::TitleDesc => ProcTrackOrder::TitleDesc,
            TrackOrder::TrackNumberAsc => ProcTrackOrder::TrackNumberAsc,
            TrackOrder::TrackNumberDesc => ProcTrackOrder::TrackNumberDesc,
            TrackOrder::UpdatedAsc => ProcTrackOrder::UpdatedAsc,
            TrackOrder::UpdatedDesc => ProcTrackOrder::UpdatedDesc
        }
    }
}

impl<'a> ProcTrackWithMultitrackContext<'a> {
    /// Compare by publication or release date/times found on the track or
    /// multitrack, falling back to title comparisons as an arbitrary but
    /// comprehensible stabilization criterion. Tracks with available date
    /// criteria are sorted to the top.
    ///
    /// There is only one valid direction in which feed entries should be
    /// sorted – ascending by publication date – consequently this function
    /// does not have parametrization for the sort direction.
    pub fn cmp_feed_criteria(
        a: &ProcTrackWithMultitrackContext,
        b: &ProcTrackWithMultitrackContext
    ) -> Ordering {
        // Below we try to collect date/time criteria that we consider
        // reasonably comparable, ordered by this preference:
        // 1. When the track was published
        // 2. When the multitrack release the track is in was published
        // 3. When the track was released
        // 4. When the multitrack release the track is in was released

        let a_date_criterion = a.track.published.as_ref().copied()
            .or(a.multitrack.and_then(|multitrack| multitrack.published))
            .or_else(|| a.track.released.map(naive_date_to_utc_date_time))
            .or_else(|| {
                a.multitrack.and_then(|multitrack| {
                    multitrack.released.map(naive_date_to_utc_date_time)
                })
            });

        let b_date_criterion = b.track.published.as_ref().copied()
            .or(b.multitrack.and_then(|multitrack| multitrack.published))
            .or_else(|| b.track.released.map(naive_date_to_utc_date_time))
            .or_else(|| {
                b.multitrack.and_then(|multitrack| {
                    multitrack.released.map(naive_date_to_utc_date_time)
                })
            });

        // If both have a usable date/time property compare that, if only one
        // has a usable date/time property sort it to the top, otherwise
        // proceed
        match (a_date_criterion, b_date_criterion) {
            (Some(a_date_criterion), Some(b_date_criterion)) => {
                return a_date_criterion.cmp(&b_date_criterion);
            }
            (Some(_), None) => return Ordering::Less,
            (None, Some(_)) => return Ordering::Greater,
            (None, None) => ()
        }

        // If both have a multitrack context, compare them by multitrack
        // title, if only one has a multitrack context compare multitrack
        // title against track title, otherwise compare track titles
        match (&a.multitrack, &b.multitrack) {
            (Some(a_multitrack), Some(b_multitrack)) => a_multitrack.title.cmp(&b_multitrack.title),
            (Some(a_multitrack), None) => a_multitrack.title.cmp(&b.track.title),
            (None, Some(b_multitrack)) => a.track.title.cmp(&b_multitrack.title),
            (None, None) => a.track.title.cmp(&b.track.title)
        }
    }
}
