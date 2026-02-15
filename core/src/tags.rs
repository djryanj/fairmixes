// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};

use serde_derive::{Deserialize, Serialize};

use crate::{
    AudioRcView,
    Catalog,
    Release,
    SourceHash,
    Track,
    TrackNumber,
};

/// This is the final mapping of a cover image to be embedded into an output audio file.
/// It only stores a source hash without any path information because faircamp anyway
/// knows from where to get the cover image (= from the release struct).
#[derive(Clone, Debug, Deserialize, Hash, PartialEq, Serialize)]
pub enum ImageEmbed {
    Copy,
    Write(SourceHash)
}

/// Set behavior for a single tag:
/// Copy - Copy 1:1 from source audio file
/// Remove - Leave out in output audio file
/// Rewrite - Rewrite from explicit/implicit data that faircamp gathers (or copy)
#[derive(Clone, Debug)]
pub enum TagAction {
    Copy,
    Remove,
    Rewrite
}

/// Set behavior for all tags:
/// Copy - Copy all tags 1:1 from source audio file
/// Custom - Define behavior on a per-tag basis (see [TagAction])
/// Remove - Write no tags at all to the output file
#[derive(Clone, Debug)]
pub enum TagAgenda {
    Copy,
    Custom {
        album: TagAction,
        album_artist: TagAction,
        artist: TagAction,
        image: TagAction,
        title: TagAction,
        track: TagAction
    },
    Remove
}

/// Based on [TagAgenda] this is the final mapping of concrete values
/// that are written to an output audio file, or in the case of copying/removing
/// the abstract instruction to copy/remove all of them.
#[derive(Clone, Debug, Deserialize, Hash, PartialEq, Serialize)]
pub enum TagMapping {
    Copy,
    Custom {
        album: Option<String>,
        album_artist: Option<String>,
        artist: Option<String>,
        image: Option<ImageEmbed>,
        title: Option<String>,
        /// Track number
        track: Option<TrackNumber>
    },
    Remove
}

impl TagAction {
    pub fn from_key(key: &str) -> Result<TagAction, String> {
        match key {
            "copy" => Ok(TagAction::Copy),
            "remove" => Ok(TagAction::Remove),
            "rewrite" => Ok(TagAction::Rewrite),
            _ => {
                let err = format!("Unknown tag action '{key}' - supported are 'copy', 'remove' and 'rewrite'");
                Err(err)
            }
        }
    }
}

impl TagAgenda {
    pub fn normalize() -> TagAgenda {
        TagAgenda::Custom {
            album: TagAction::Rewrite,
            album_artist: TagAction::Rewrite,
            artist: TagAction::Rewrite,
            image: TagAction::Remove,
            title: TagAction::Rewrite,
            track: TagAction::Rewrite
        }
    }

    pub fn set(
        &mut self,
        tag_key: &str,
        action_key:
        &str
    ) -> Result<(), String> {
        match self {
            TagAgenda::Copy => {
                *self = TagAgenda::Custom {
                    album: TagAction::Copy,
                    album_artist: TagAction::Copy,
                    artist: TagAction::Copy,
                    image: TagAction::Copy,
                    title: TagAction::Copy,
                    track: TagAction::Copy
                }
            }
            TagAgenda::Custom { .. } => (),
            TagAgenda::Remove => {
                *self = TagAgenda::Custom {
                    album: TagAction::Remove,
                    album_artist: TagAction::Remove,
                    artist: TagAction::Remove,
                    image: TagAction::Remove,
                    title: TagAction::Remove,
                    track: TagAction::Remove
                }
            }
        }

        if let TagAgenda::Custom { album, album_artist, artist, image, title, track } = self {
            match TagAction::from_key(action_key) {
                Ok(action) => {
                    match tag_key {
                        "album" => *album = action,
                        "album_artist" => *album_artist = action,
                        "artist" => *artist = action,
                        "image" => *image = action,
                        "title" => *title = action,
                        "track" => *track = action,
                        _ => {
                            let err = format!("Unknown tag key '{tag_key}' - supported are 'album', 'album_artist', 'artist', 'image', 'title' and 'track'");
                            return Err(err);
                        }
                    }
                }
                Err(err) => return Err(err)
            }
        }

        Ok(())
    }
}

impl TagMapping {
    pub fn for_multitrack_track(
        audio_view: &AudioRcView,
        catalog: &Catalog,
        release: &Release,
        track: &Track,
        track_number: TrackNumber
    ) -> TagMapping {
        match track.tag_agenda.resolved() {
            TagAgenda::Copy => TagMapping::Copy,
            TagAgenda::Custom {
                album: album_action,
                album_artist: album_artist_action,
                artist: artist_action,
                image: image_action,
                title: title_action,
                track: track_action
            } => {
                let audio = audio_view.borrow();
                let (release_main_artists, _release_support_artists) = release.artists(catalog);
                let track_artists = track.artists(catalog);

                let album_mapped = match album_action {
                    TagAction::Copy => audio.tag_meta.album.clone(),
                    TagAction::Remove => None,
                    TagAction::Rewrite => Some(release.title())
                };

                let album_artist_mapped = match album_artist_action {
                    TagAction::Copy => {
                        match audio.tag_meta.album_artists.is_empty() {
                            true => None,
                            false => Some(audio.tag_meta.album_artists.join(", "))
                        }
                    }
                    TagAction::Remove => None,
                    TagAction::Rewrite => {
                        if release_main_artists.is_empty() ||
                            release.tracks_ref().iter().all(|track| {
                                let iterated_track_artists = track.artists(catalog);

                                // Does any of the release main artists NOT
                                // appear on this iterated track?
                                for release_main_artist in &release_main_artists {
                                    if !iterated_track_artists
                                        .iter()
                                        .any(|iterated_track_artist| iterated_track_artist != release_main_artist) {
                                        return false;
                                    }
                                }

                                // Does any of the artists on this iterated track
                                // NOT appear as a release main artist? (inverse of above)
                                for iterated_track_artist in &iterated_track_artists {
                                    if !release_main_artists
                                        .iter()
                                        .any(|release_main_artist| release_main_artist != iterated_track_artist) {
                                        return false;
                                    }
                                }

                                true
                            }) {
                            // The album artist tag is not needed when ...
                            // - We don't know the release's main artist(s) (not sure if that can even be the case, but for correctness sake)
                            // - Each track is by the same artist(s), which are at the same time also the release's main artist(s)
                            None
                        } else {
                            let album_artists = release_main_artists
                                .iter()
                                .map(|artist| artist.clone())
                                .collect::<Vec<String>>()
                                .join(", ");

                            Some(album_artists)
                        }
                    }
                };

                let artist_mapped = match artist_action {
                    TagAction::Copy => {
                        match audio.tag_meta.artists.is_empty() {
                            true => None,
                            false => Some(audio.tag_meta.artists.join(", "))
                        }
                    }
                    TagAction::Remove => None,
                    TagAction::Rewrite => {
                        // TODO: If there are no track artists, should we use release_main_artists instead?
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
                };

                let image_mapped = match image_action {
                    TagAction::Copy => Some(ImageEmbed::Copy),
                    TagAction::Remove => None,
                    TagAction::Rewrite => {
                        if let Some(described_image) = &track.cover {
                            Some(ImageEmbed::Write(described_image.borrow().hash.clone()))
                        } else if let Some(described_image) = &release.cover {
                            Some(ImageEmbed::Write(described_image.borrow().hash.clone()))
                        } else {
                            None
                        }
                    }
                };

                let title_mapped = match title_action {
                    TagAction::Copy => audio.tag_meta.title.clone(),
                    TagAction::Remove => None,
                    TagAction::Rewrite => Some(track.title())
                };

                let track_mapped = match track_action {
                    TagAction::Copy => {
                        audio.tag_meta.track_number
                            .map(|track_number| TrackNumber(track_number as usize))
                    }
                    TagAction::Remove => None,
                    // TODO: Maybe rethink this one (also with new additions of heuristic audio meta)
                    // This does intentionally not (directly) utilize track number metadata
                    // gathered from the original audio files, here's why:
                    // - If all tracks came with track number metadata, the tracks will have
                    //   been sorted by it, and hence we arrive at the same result anyway (except
                    //   if someone supplied track number metadata that didn't regularly go from
                    //   1 to [n] in steps of 1, which is however quite an edge case and raises
                    //   questions also regarding presentation on the release page itself.)
                    // - If no track metadata was supplied, we here use the same order as has
                    //   been determined when the Release is built (alphabetical)
                    // - If there was a mix of tracks with track numbers and tracks without, it's
                    //   going to be a bit of a mess (hard to do anything about it), but this will
                    //   also show on the release page itself already
                    TagAction::Rewrite => Some(track_number)
                };

                TagMapping::Custom {
                    album: album_mapped,
                    album_artist: album_artist_mapped,
                    artist: artist_mapped,
                    image: image_mapped,
                    title: title_mapped,
                    track: track_mapped
                }
            }
            TagAgenda::Remove => TagMapping::Remove
        }
    }

    pub fn for_standalone_track(
        audio_view: &AudioRcView,
        catalog: &Catalog,
        track: &Track,
        track_number: TrackNumber
    ) -> TagMapping {
        match track.tag_agenda.resolved() {
            TagAgenda::Copy => TagMapping::Copy,
            TagAgenda::Custom {
                album: album_action,
                album_artist: album_artist_action,
                artist: artist_action,
                image: image_action,
                title: title_action,
                track: track_action
            } => {
                let audio = audio_view.borrow();
                let track_artists = track.artists(catalog);

                let album_mapped = match album_action {
                    TagAction::Copy => audio.tag_meta.album.clone(),
                    TagAction::Remove => None,
                    // TODO: We could think about a "multitrack.title"
                    // property in track manifests that provides an
                    // (override) album title even for stand-alone tracks
                    // (to be used here), but think that through first.
                    TagAction::Rewrite => None
                };

                let album_artist_mapped = match album_artist_action {
                    TagAction::Copy => {
                        match audio.tag_meta.album_artists.is_empty() {
                            true => None,
                            false => Some(audio.tag_meta.album_artists.join(", "))
                        }
                    }
                    TagAction::Remove => None,
                    TagAction::Rewrite => None
                };

                let artist_mapped = match artist_action {
                    TagAction::Copy => {
                        match audio.tag_meta.artists.is_empty() {
                            true => None,
                            false => Some(audio.tag_meta.artists.join(", "))
                        }
                    }
                    TagAction::Remove => None,
                    TagAction::Rewrite => {
                        match track_artists.is_empty() {
                            true => None,
                            false => Some(
                                track_artists.join(", ")
                            )
                        }
                    }
                };

                let image_mapped = match image_action {
                    TagAction::Copy => Some(ImageEmbed::Copy),
                    TagAction::Remove => None,
                    TagAction::Rewrite => {
                        if let Some(described_image) = &track.cover {
                            Some(ImageEmbed::Write(described_image.borrow().hash.clone()))
                        } else {
                            None
                        }
                    }
                };

                let title_mapped = match title_action {
                    TagAction::Copy => audio.tag_meta.title.clone(),
                    TagAction::Remove => None,
                    TagAction::Rewrite => Some(track.title())
                };

                let track_mapped = match track_action {
                    TagAction::Copy => {
                        audio.tag_meta.track_number
                            .map(|track_number| TrackNumber(track_number as usize))
                    }
                    TagAction::Remove => None,
                    // TODO: Maybe rethink this one (also with new additions of heuristic audio meta)
                    // This does intentionally not (directly) utilize track number metadata
                    // gathered from the original audio files, here's why:
                    // - If all tracks came with track number metadata, the tracks will have
                    //   been sorted by it, and hence we arrive at the same result anyway (except
                    //   if someone supplied track number metadata that didn't regularly go from
                    //   1 to [n] in steps of 1, which is however quite an edge case and raises
                    //   questions also regarding presentation on the release page itself.)
                    // - If no track metadata was supplied, we here use the same order as has
                    //   been determined when the Release is built (alphabetical)
                    // - If there was a mix of tracks with track numbers and tracks without, it's
                    //   going to be a bit of a mess (hard to do anything about it), but this will
                    //   also show on the release page itself already
                    TagAction::Rewrite => Some(track_number)
                };

                TagMapping::Custom {
                    album: album_mapped,
                    album_artist: album_artist_mapped,
                    artist: artist_mapped,
                    image: image_mapped,
                    title: title_mapped,
                    track: track_mapped
                }
            }
            TagAgenda::Remove => TagMapping::Remove
        }
    }

    /// The `Copy` mapping does not require audio processing as the tags can
    /// be left exactly as they are on the source audio material. The
    /// `Custom` mapping always requires processing because even if all tags
    /// are set to `Copy` on a granular level, this mode still reduces tags
    /// to the subset that is handled by faircamp.
    pub fn requires_processing(&self) -> bool {
        match self {
            TagMapping::Copy => false,
            TagMapping::Custom { .. } => true,
            TagMapping::Remove => true
        }
    }
}

impl Display for TagMapping {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        let text = match self {
            TagMapping::Copy => "Copy tags verbatim",
            TagMapping::Custom { .. } => "Custom tag mapping",
            TagMapping::Remove => "Remove all tags"
        };

        write!(formatter, "{}", text)
    }
}
