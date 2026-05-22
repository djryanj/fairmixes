// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use lewton::inside_ogg::OggStreamReader;

use faircamp_util::ffs;

use super::TagMeta;
use super::{
    parse_track_number_ignoring_total_tracks,
    trim_and_reject_empty
};

pub fn extract(path: &Path) -> Result<TagMeta, ffs::Error> {
    let file = ffs::open(path)?;

    match OggStreamReader::new(file) {
        Ok(reader) => {
            let comment_header = reader.comment_hdr;

            let mut album = None;
            let mut album_artists = Vec::new();
            let mut artists = Vec::new();
            let mut number = None;
            let mut title = None;

            // See https://xiph.org/vorbis/doc/v-comment.html for some
            // pointers on possible standard field names (no guarantee that
            // this matches real life usage). Note that the keys are notably
            // in arbitrary case – we've observed both lower and upper case
            // variants in the wild.

            for (key, value) in &comment_header.comment_list {
                if key.eq_ignore_ascii_case("album") {
                    if let Some(trimmed) = trim_and_reject_empty(&value) {
                        album = Some(trimmed);
                    }
                } else if
                    key.eq_ignore_ascii_case("albumartist") ||
                    key.eq_ignore_ascii_case("album artist")
                {
                    if let Some(trimmed) = trim_and_reject_empty(&value) {
                        album_artists.push(trimmed);
                    }
                } else if key.eq_ignore_ascii_case("artist") {
                    if let Some(trimmed) = trim_and_reject_empty(&value) {
                        artists.push(trimmed);
                    }
                } else if key.eq_ignore_ascii_case("title") {
                    if let Some(trimmed) = trim_and_reject_empty(&value) {
                        title = Some(trimmed);
                    }
                } else if
                    key.eq_ignore_ascii_case("track_number") ||
                    key.eq_ignore_ascii_case("tracknumber")
                {
                    if let Some(track_number) = parse_track_number_ignoring_total_tracks(&value) {
                        number = Some(track_number);
                    }
                }
            }

            let tag_meta = TagMeta::Valid {
                album,
                album_artists,
                artists,
                number,
                title
            };

            Ok(tag_meta)
        }
        Err(err) => {
            let tag_meta = TagMeta::Invalid(err.to_string());

            Ok(tag_meta)
        }
    }
}
