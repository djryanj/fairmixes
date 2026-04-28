// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};

use serde_derive::{Serialize, Deserialize};

use crate::{
    AudioFormat,
    AudioFormatFamily
};

/// A higher-level audio format representation that only covers
/// all audio formats that can be enabled for download. Routinely
/// "casted" to the more generic AudioFormat where needed.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum DownloadFormat {
    Aac,
    Aiff,
    Alac,
    Flac,
    Mp3,
    OggVorbis,
    Opus48Kbps,
    Opus96Kbps,
    Opus128Kbps,
    Original,
    Wav
}

impl DownloadFormat {
    pub const ALL_FORMATS: &[DownloadFormat] = &[
        DownloadFormat::Aac,
        DownloadFormat::Aiff,
        DownloadFormat::Alac,
        DownloadFormat::Flac,
        DownloadFormat::Mp3,
        DownloadFormat::OggVorbis,
        DownloadFormat::Opus48Kbps,
        DownloadFormat::Opus96Kbps,
        DownloadFormat::Opus128Kbps,
        DownloadFormat::Original,
        DownloadFormat::Wav
    ];

    /// DownloadFormat is a more user-facing abstraction over AudioFormat,
    /// but when we go towards transcoding etc. we "downcast" it into the
    /// more generic, internal AudioFormat representation.
    pub fn as_audio_format(&self) -> AudioFormat {
        match self {
            DownloadFormat::Aac => AudioFormat::Aac,
            DownloadFormat::Aiff => AudioFormat::Aiff,
            DownloadFormat::Alac => AudioFormat::Alac,
            DownloadFormat::Flac => AudioFormat::Flac,
            DownloadFormat::Mp3 => AudioFormat::Mp3VbrV0,
            DownloadFormat::OggVorbis => AudioFormat::OggVorbis,
            DownloadFormat::Opus48Kbps => AudioFormat::Opus48Kbps,
            DownloadFormat::Opus96Kbps => AudioFormat::Opus96Kbps,
            DownloadFormat::Opus128Kbps => AudioFormat::Opus128Kbps,
            DownloadFormat::Original => AudioFormat::Original,
            DownloadFormat::Wav => AudioFormat::Wav
        }
    }

    pub fn is_lossless(
        &self,
        source_format_family: AudioFormatFamily
    ) -> bool {
        match self {
            DownloadFormat::Aac |
            DownloadFormat::Mp3 |
            DownloadFormat::OggVorbis |
            DownloadFormat::Opus48Kbps |
            DownloadFormat::Opus96Kbps |
            DownloadFormat::Opus128Kbps => false,
            DownloadFormat::Aiff |
            DownloadFormat::Alac |
            DownloadFormat::Flac |
            DownloadFormat::Wav => true,
            DownloadFormat::Original => source_format_family.is_lossless()
        }
    }

    /// A more verbose, user-facing description
    pub fn user_label(&self) -> &str {
        match self {
            DownloadFormat::Aac => "AAC",
            DownloadFormat::Aiff => "AIFF",
            DownloadFormat::Alac => "ALAC",
            DownloadFormat::Flac => "FLAC",
            DownloadFormat::Mp3 => "MP3",
            DownloadFormat::OggVorbis => "Ogg Vorbis",
            DownloadFormat::Opus48Kbps => "Opus 48Kbps",
            DownloadFormat::Opus96Kbps => "Opus 96Kbps",
            DownloadFormat::Opus128Kbps => "Opus 128Kbps",
            DownloadFormat::Original => "Original",
            DownloadFormat::Wav => "WAV"
        }
    }
}

impl Display for DownloadFormat {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        let text = match self {
            DownloadFormat::Aac => "AAC",
            DownloadFormat::Aiff => "AIFF",
            DownloadFormat::Alac => "ALAC",
            DownloadFormat::Flac => "FLAC",
            DownloadFormat::Mp3 => "MP3",
            DownloadFormat::OggVorbis => "Ogg Vorbis",
            DownloadFormat::Opus48Kbps => "Opus 48Kbps",
            DownloadFormat::Opus96Kbps => "Opus 96Kbps",
            DownloadFormat::Opus128Kbps => "Opus 128Kbps",
            DownloadFormat::Original => "Original",
            DownloadFormat::Wav => "WAV"
        };

        write!(formatter, "{}", text)
    }
}

impl Into<&str> for &DownloadFormat {
    fn into(self) -> &'static str {
        match self {
            DownloadFormat::Aac => "aac",
            DownloadFormat::Aiff => "aiff",
            DownloadFormat::Alac => "alac",
            DownloadFormat::Flac => "flac",
            DownloadFormat::Mp3 => "mp3",
            DownloadFormat::OggVorbis => "ogg_vorbis",
            DownloadFormat::Opus48Kbps => "opus_48",
            DownloadFormat::Opus96Kbps => "opus_96",
            DownloadFormat::Opus128Kbps => "opus_128",
            DownloadFormat::Original => "original",
            DownloadFormat::Wav => "wav"
        }
    }
}

impl TryFrom<&str> for DownloadFormat {
    type Error = &'static [&'static str];

    fn try_from(key: &str) -> Result<DownloadFormat, &'static [&'static str]> {
        match key {
            "aac" => Ok(DownloadFormat::Aac),
            "aiff" => Ok(DownloadFormat::Aiff),
            "alac" => Ok(DownloadFormat::Alac),
            "flac" => Ok(DownloadFormat::Flac),
            "mp3" => Ok(DownloadFormat::Mp3),
            "ogg_vorbis" => Ok(DownloadFormat::OggVorbis),
            "opus_48" => Ok(DownloadFormat::Opus48Kbps),
            "opus_96" => Ok(DownloadFormat::Opus96Kbps),
            "opus_128" => Ok(DownloadFormat::Opus128Kbps),
            "original" => Ok(DownloadFormat::Original),
            "wav" => Ok(DownloadFormat::Wav),
            _ => Err(&[
                "aac",
                "aiff",
                "alac",
                "flac",
                "mp3",
                "ogg_vorbis",
                "opus_48",
                "opus_96",
                "opus_128",
                "original",
                "wav"
            ])
        }
    }
}
