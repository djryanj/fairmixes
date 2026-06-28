// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};

use serde_derive::{Deserialize, Serialize};

use crate::{
    AudioView,
    Multitrack,
    Site,
    Track,
    TrackNumber,
};

use super::{ImageEmbed, Retag, TagAgenda};

/// Based on [TagAgenda] this is the final mapping of concrete values that are
/// written to an output audio file. In the case of copying/untagging it is
/// the abstract instruction to copy/remove all tags.
#[derive(Clone, Debug, Deserialize, Hash, PartialEq, Serialize)]
pub enum TagMapping {
    Copy,
    Retag {
        album: Option<String>,
        album_artist: Option<String>,
        artist: Option<String>,
        image: Option<ImageEmbed>,
        title: Option<String>,
        track: Option<TrackNumber>
    },
    Untag
}

impl TagMapping {
    pub fn for_multitrack_track(
        audio_view: &AudioView,
        multitrack: &Multitrack,
        site: &Site,
        track: &Track
    ) -> TagMapping {
        match track.tags() {
            TagAgenda::Copy => TagMapping::Copy,
            TagAgenda::Retag {
                album: album_action,
                album_artist: album_artist_action,
                artist: artist_action,
                image: image_action,
                title: title_action,
                track: track_action
            } => {
                let multitrack_artists = multitrack.artists(site);
                let track_artists = track.artists(site);

                let album_mapped = match album_action {
                    Retag::Auto => Some(multitrack.title()),
                    Retag::Copy => audio_view.tag_meta.album().clone(),
                    Retag::Omit => None
                };

                let album_artist_mapped = match album_artist_action {
                    Retag::Auto => {
                        if multitrack_artists.is_empty() ||
                            multitrack.public_tracks_unsorted().iter().all(|track| {
                                let iterated_track_artists = track.artists(site);

                                // Does any of the multitrack artists NOT appear on this iterated
                                // track?
                                for multitrack_artist in &multitrack_artists {
                                    if !iterated_track_artists
                                        .iter()
                                        .any(|iterated_track_artist| iterated_track_artist != multitrack_artist) {
                                        return false;
                                    }
                                }

                                // Does any of the artists on this iterated track NOT appear as a
                                // multitrack artist?(inverse of above)
                                for iterated_track_artist in &iterated_track_artists {
                                    if !multitrack_artists
                                        .iter()
                                        .any(|multitrack_artist| multitrack_artist != iterated_track_artist) {
                                        return false;
                                    }
                                }

                                true
                            })
                        {
                            // The album artist tag is not needed when ...
                            // - There are no multitrack artist(s) (e.g. a podcast where neither the
                            //   multitrack nor the tracks have artists specified because it does
                            //   not apply)
                            // - Each track is by the same artist(s), which are at the same time
                            //   also the multitrack's artist(s)
                            None
                        } else {
                            let album_artists = multitrack_artists
                                .iter()
                                .map(|artist| artist.clone())
                                .collect::<Vec<String>>()
                                .join(", ");

                            Some(album_artists)
                        }
                    }
                    Retag::Copy => {
                        match audio_view.tag_meta.album_artists().is_empty() {
                            true => None,
                            false => Some(audio_view.tag_meta.album_artists().join(", "))
                        }
                    }
                    Retag::Omit => None
                };

                let artist_mapped = match artist_action {
                    Retag::Auto => {
                        // TODO: If there are no track artists, should we use multitrack_artists instead?
                        match track_artists.is_empty() {
                            true => None,
                            false => Some(
                                track_artists
                                    .iter()
                                    .map(|artist| artist.clone())
                                    .collect::<Vec<String>>()
                                    .join(", ")
                            )
                        }
                    }
                    Retag::Copy => {
                        match audio_view.tag_meta.artists().is_empty() {
                            true => None,
                            false => Some(audio_view.tag_meta.artists().join(", "))
                        }
                    }
                    Retag::Omit => None
                };

                let image_mapped = match image_action {
                    Retag::Auto => {
                        if let Some(image_view) = track.cover() {
                            Some(ImageEmbed::Write(image_view.hash.clone()))
                        } else if let Some(image_view) = multitrack.cover() {
                            Some(ImageEmbed::Write(image_view.hash.clone()))
                        } else {
                            Some(ImageEmbed::Copy)
                        }
                    }
                    Retag::Copy => Some(ImageEmbed::Copy),
                    Retag::Omit => None
                };

                let title_mapped = match title_action {
                    Retag::Auto => Some(track.title()),
                    Retag::Copy => audio_view.tag_meta.title().clone(),
                    Retag::Omit => None
                };

                let track_mapped = match track_action {
                    Retag::Auto => track.number().map(|number| TrackNumber(number)),
                    Retag::Copy => {
                        audio_view.tag_meta.number().map(|number| TrackNumber(number))
                    }
                    Retag::Omit => None
                };

                TagMapping::Retag {
                    album: album_mapped,
                    album_artist: album_artist_mapped,
                    artist: artist_mapped,
                    image: image_mapped,
                    title: title_mapped,
                    track: track_mapped
                }
            }
            TagAgenda::Untag => TagMapping::Untag
        }
    }

    pub fn for_standalone_track(
        audio_view: &AudioView,
        site: &Site,
        track: &Track
    ) -> TagMapping {
        match track.tags() {
            TagAgenda::Copy => TagMapping::Copy,
            TagAgenda::Retag {
                album: album_action,
                album_artist: album_artist_action,
                artist: artist_action,
                image: image_action,
                title: title_action,
                track: track_action
            } => {
                let track_artists = track.artists(site);

                let album_mapped = match album_action {
                    // TODO: We could think about a "multitrack.title" property in track manifests
                    // that provides an(override) album title even for stand-alone tracks(to be
                    // used here), but that needs very careful consideration.
                    Retag::Auto => {
                        audio_view.tag_meta.album().clone()
                            .or_else(|| Some(track.title()))
                    }
                    Retag::Copy => audio_view.tag_meta.album().clone(),
                    Retag::Omit => None
                };

                let album_artist_mapped = match album_artist_action {
                    Retag::Auto => None,
                    Retag::Copy => {
                        match audio_view.tag_meta.album_artists().is_empty() {
                            true => None,
                            false => Some(audio_view.tag_meta.album_artists().join(", "))
                        }
                    }
                    Retag::Omit => None
                };

                let artist_mapped = match artist_action {
                    Retag::Auto => {
                        match track_artists.is_empty() {
                            true => None,
                            false => Some(
                                track_artists.join(", ")
                            )
                        }
                    }
                    Retag::Copy => {
                        match audio_view.tag_meta.artists().is_empty() {
                            true => None,
                            false => Some(audio_view.tag_meta.artists().join(", "))
                        }
                    }
                    Retag::Omit => None
                };

                let image_mapped = match image_action {
                    Retag::Auto => {
                        if let Some(image_view) = track.cover() {
                            Some(ImageEmbed::Write(image_view.hash.clone()))
                        } else {
                            Some(ImageEmbed::Copy)
                        }
                    }
                    Retag::Copy => Some(ImageEmbed::Copy),
                    Retag::Omit => None
                };

                let title_mapped = match title_action {
                    Retag::Auto => Some(track.title()),
                    Retag::Copy => audio_view.tag_meta.title().clone(),
                    Retag::Omit => None
                };

                let track_mapped = match track_action {
                    Retag::Auto => track.number().map(|number| TrackNumber(number)),
                    Retag::Copy => {
                        audio_view.tag_meta.number().map(|number| TrackNumber(number))
                    }
                    Retag::Omit => None
                };

                TagMapping::Retag {
                    album: album_mapped,
                    album_artist: album_artist_mapped,
                    artist: artist_mapped,
                    image: image_mapped,
                    title: title_mapped,
                    track: track_mapped
                }
            }
            TagAgenda::Untag => TagMapping::Untag
        }
    }

    /// The `Copy` mapping does not require audio processing as the tags can
    /// be left exactly as they are on the source audio material. The `Retag`
    /// mapping always requires processing because even if all tags are set
    /// to `Copy` on a granular level, this mode still wipes all other tags
    /// and reduces tags to the subset that is handled by faircamp.
    pub fn requires_processing(&self) -> bool {
        match self {
            TagMapping::Copy => false,
            TagMapping::Retag { .. } => true,
            TagMapping::Untag => true
        }
    }
}

impl Display for TagMapping {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        let text = match self {
            TagMapping::Copy => "Copy",
            TagMapping::Retag { .. } => "Retag",
            TagMapping::Untag => "Untag"
        };

        write!(formatter, "{}", text)
    }
}
