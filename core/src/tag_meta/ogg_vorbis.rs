// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs::File;
use std::io;
use std::path::Path;

use lewton::inside_ogg::OggStreamReader;

use super::TagMeta;
use super::{
    parse_track_number_ignoring_total_tracks,
    trim_and_reject_empty
};

pub fn extract(path: &Path) -> Result<TagMeta, io::Error> {
    let file = File::open(path)?;

    match OggStreamReader::new(file) {
        Ok(reader) => {
            let comment_header = reader.comment_hdr;

            let mut album = None;
            let mut album_artists = Vec::new();
            let mut artists = Vec::new();
            let mut title = None;
            let mut track_number = None;

            for (key, value) in comment_header.comment_list {
                match key.as_str() {
                    "album" => if let Some(trimmed) = trim_and_reject_empty(&value) {
                        album = Some(trimmed);
                    }
                    "albumartist" |
                    "album artist" => if let Some(trimmed) = trim_and_reject_empty(&value) {
                        album_artists.push(trimmed);
                    }
                    "artist" => if let Some(trimmed) = trim_and_reject_empty(&value) {
                        artists.push(trimmed);
                    }
                    "title" => if let Some(trimmed) = trim_and_reject_empty(&value) {
                        title = Some(trimmed);
                    }
                    "track_number" => if let Some(number) = parse_track_number_ignoring_total_tracks(&value) {
                        track_number = Some(number);
                    }
                    _ => ()
                }
            }

            let tag_meta = TagMeta::Valid {
                album,
                album_artists,
                artists,
                title,
                track_number
            };

            Ok(tag_meta)
        }
        Err(err) => {
            let tag_meta = TagMeta::Invalid(err.to_string());

            Ok(tag_meta)
        }
    }
}
