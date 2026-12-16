// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

/// Vorbis comment reference:
/// - https://www.xiph.org/vorbis/doc/v-comment.html
/// - https://datatracker.ietf.org/doc/html/draft-ietf-cellar-flac-04#name-standard-field-names
/// - https://picard-docs.musicbrainz.org/en/variables/variables.html
///
/// ID3 reference:
/// - http://www.unixgods.org/Ruby/ID3/docs/ID3_comparison.html

use std::path::Path;

use serde_derive::{Serialize, Deserialize};

use faircamp_util::ffs;

use crate::{
    Context,
    Processing,
    ProcessingMessageCategory,
    Reporter
};

mod aiff;
mod alac;
mod flac;
mod id3_util;
mod mp3;
mod ogg_vorbis;
mod opus;
mod wav;

use id3_util::Id3Util;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum TagMeta {
    Invalid(String),
    None,
    Valid {
        /// The album name as provided by tags
        album: Option<String>,
        /// The album artists as provided by tags
        /// (Vec because some tag standards support multiple artists)
        album_artists: Vec<String>,
        /// The track artists as provided by tags
        /// (Vec because some tag standards support multiple artists)
        artists: Vec<String>,
        /// The track number as provided by tags
        number: Option<u32>,
        /// The track title as provided by tags
        title: Option<String>
    }
}


/// Sometimes a tag storing the track number might contain either only
/// the track number ("01") or also the total track count ("01/07").
/// We don't ever need the total track count so this is a parsing routine
/// that extracts only the track number. This function practically also
/// accepts nonsense like "01/boom", happily returning 1, as there's
/// not really any harm coming from that.
fn parse_track_number_ignoring_total_tracks(string: &str) -> Option<u32> {
    let mut split_by_slash = string.trim().split('/');

    if let Some(first_token) = split_by_slash.next() {
        match first_token.trim_end().parse::<u32>() {
            Ok(number) => Some(number),
            Err(_) => None
        }
    } else {
        None
    }
}

/// Return None if the passed string is empty or all whitespace,
/// otherwise pass Some(String) containing the trimmed input string.
fn trim_and_reject_empty(string: &str) -> Option<String> {
    match string.trim() {
        "" => None,
        trimmed => Some(trimmed.to_string())
    }
}

impl TagMeta {
    pub fn album(&self) -> &Option<String> {
        match self {
            TagMeta::Invalid(_) => &None,
            TagMeta::None => &None,
            TagMeta::Valid { album, .. } => &album
        }
    }

    pub fn album_artists(&self) -> &[String] {
        match self {
            TagMeta::Invalid(_) => &[],
            TagMeta::None => &[],
            TagMeta::Valid { album_artists, .. } => album_artists
        }
    }

    pub fn artists(&self) -> &[String] {
        match self {
            TagMeta::Invalid(_) => &[],
            TagMeta::None => &[],
            TagMeta::Valid { artists, .. } => artists
        }
    }

    pub fn error(&self) -> Option<&str> {
        match self {
            TagMeta::Invalid(error) => Some(error),
            TagMeta::None => None,
            TagMeta::Valid { .. } => None
        }
    }

    pub fn extract<R: Reporter>(
        context: &Context,
        extension: &str,
        processing: &Processing<R>,
        relative_path: &Path
    ) -> Result<TagMeta, ffs::Error> {
        let message = format!("{:?} (Reading tag metadata)", relative_path);
        processing.report(ProcessingMessageCategory::AudioAnalysis, message);

        let absolute_path = context.site_dir.join(relative_path);

        let tag_meta = match extension {
            "aac" => {
                // AAC is not yet supported as an input file - there was
                // previously no library available for this. We could use
                // ffmpeg and ffprobe to work around this but given aac
                // is not a good input format either, and proprietary,
                // this has low to no priority.
                unreachable!()
            }
            "aif" |
            "aifc" |
            "aiff" => aiff::extract(&absolute_path),
            "alac" => alac::extract(&absolute_path),
            // The tags of an .m4a are MP4 tags whatever codec it holds, which is what this reads.
            "m4a" => alac::extract(&absolute_path),
            "flac" => flac::extract(&absolute_path),
            "mp3" => mp3::extract(&absolute_path),
            "ogg" => ogg_vorbis::extract(&absolute_path)?,
            "opus" => opus::extract(&absolute_path),
            "wav" => wav::extract(&absolute_path),
            _ => unreachable!()
        };

        Ok(tag_meta)
    }

    pub fn number(&self) -> &Option<u32> {
        match self {
            TagMeta::Invalid(_) => &None,
            TagMeta::None => &None,
            TagMeta::Valid { number, .. } => &number
        }
    }

    pub fn title(&self) -> &Option<String> {
        match self {
            TagMeta::Invalid(_) => &None,
            TagMeta::None => &None,
            TagMeta::Valid { title, .. } => &title
        }
    }
}
