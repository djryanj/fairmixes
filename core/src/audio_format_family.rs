// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_derive::{Serialize, Deserialize};

/// A generic audio format representation that is agnostic of bitrate
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum AudioFormatFamily {
    Aac,
    Aiff,
    Alac,
    Flac,
    Mp3,
    OggVorbis,
    Opus,
    Wav
}

impl AudioFormatFamily {
    pub fn from_extension_unchecked(extension: &str) -> AudioFormatFamily {
        match extension {
            "aac" => AudioFormatFamily::Aac,
            "aif" |
            "aifc" |
            "aiff" => AudioFormatFamily::Aiff,
            "alac" => AudioFormatFamily::Alac,
            "flac" => AudioFormatFamily::Flac,
            "mp3" => AudioFormatFamily::Mp3,
            "ogg" => AudioFormatFamily::OggVorbis,
            "opus" => AudioFormatFamily::Opus,
            "wav" => AudioFormatFamily::Wav,
            _ => unimplemented!()
        }
    }

    // Strictly speaking this determination is not correct for all formats
    // (some may contain either lossless or lossy material) but for 99% of
    // what's out in the wild, this works fine, and our usage of this
    // property is non-critical anyhow.
    pub fn is_lossless(&self) -> bool {
        match self {
            AudioFormatFamily::Aac |
            AudioFormatFamily::Mp3 |
            AudioFormatFamily::OggVorbis |
            AudioFormatFamily::Opus => false,
            AudioFormatFamily::Aiff |
            AudioFormatFamily::Alac |
            AudioFormatFamily::Flac |
            AudioFormatFamily::Wav => true
        }
    }
}
