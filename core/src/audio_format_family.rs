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

    /// An .m4a is a container: AAC and ALAC both live in one, so the codec ffprobe found decides.
    /// With no answer (ffmpeg missing, unreadable file) it is treated as AAC, and reading it
    /// then fails with the real reason.
    pub fn from_m4a_codec(codec: Option<&str>) -> AudioFormatFamily {
        match codec {
            Some("alac") => AudioFormatFamily::Alac,
            _ => AudioFormatFamily::Aac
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_m4a_is_alac_only_when_the_codec_says_so() {
        assert_eq!(AudioFormatFamily::from_m4a_codec(Some("alac")), AudioFormatFamily::Alac);
        assert_eq!(AudioFormatFamily::from_m4a_codec(Some("aac")), AudioFormatFamily::Aac);
        assert_eq!(AudioFormatFamily::from_m4a_codec(None), AudioFormatFamily::Aac);
    }
}
