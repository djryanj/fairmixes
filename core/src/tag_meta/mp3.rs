// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use id3::{ErrorKind, Tag, TagLike};

use super::{TagMeta, Id3Util};

pub fn extract(path: &Path) -> TagMeta {
    match Tag::read_from_path(path) {
        Ok(tag) => {
            let id3_util = Id3Util::new(&tag);

            let album = id3_util.album();
            let album_artists = id3_util.album_artists();
            let artists = id3_util.artists();
            let title = id3_util.title();

            TagMeta::Valid {
                album,
                album_artists,
                artists,
                number: tag.track(),
                title
            }
        }
        Err(err) => {
            if matches!(err.kind, ErrorKind::NoTag) {
                TagMeta::None
            } else {
                TagMeta::Invalid(err.to_string())
            }
        }
    }
}
