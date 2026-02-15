// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use id3::{Tag, TagLike};

use super::{TagMeta, Id3Util};

pub fn extract(path: &Path) -> Result<TagMeta, String> {
    let audio_meta = if let Ok(tag) = Tag::read_from_path(path) {
        let id3_util = Id3Util::new(&tag);

        let album = id3_util.album();
        let album_artists = id3_util.album_artists();
        let artists = id3_util.artists();
        let title = id3_util.title();

        TagMeta {
            album,
            album_artists,
            artists,
            title,
            track_number: tag.track()
        }
    } else {
        TagMeta {
            album: None,
            album_artists: Vec::new(),
            artists: Vec::new(),
            title: None,
            track_number: None
        }
    };

    Ok(audio_meta)
}
