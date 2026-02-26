// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use mp4parse::TryString;

use crate::decode::alac;

use super::TagMeta;

/// Extract tags using mp4parse
pub fn extract(path: &Path) -> TagMeta {
    match alac::decode_meta(path) {
        Some(meta) => {
            let album = extract_single(meta.album); // '©alb'
            let album_artists = extract_multiple(meta.album_artist); // 'aART'
            let artists = extract_multiple(meta.artist); // '©art' or '©ART'
            let title = extract_single(meta.title); // '©nam'

            let track_number = meta.track_number.map(|number| number as u32);

            TagMeta::Valid {
                album,
                album_artists,
                artists,
                title,
                track_number
            }
        }
        None => {
            TagMeta::Invalid(String::from("No tags found in source file"))
        }
    }
}

fn extract_multiple(metadata_option: Option<TryString>) -> Vec<String> {
    match metadata_option {
        Some(try_string) => match String::from_utf8(try_string.to_vec()) {
            Ok(string) => vec![string],
            Err(_) => Vec::new()
        }
        None => Vec::new()
    }
}

fn extract_single (metadata_option: Option<TryString>) -> Option<String> {
    match metadata_option {
        Some(try_string) => match String::from_utf8(try_string.to_vec()) {
            Ok(string) => Some(string),
            Err(_) => None
        }
        None => None
    }
}
