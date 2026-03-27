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
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum DownloadFormat {
    Aac,
    Aiff,
    Alac,
    Flac,
    Mp3VbrV0,
    OggVorbis,
    Opus48Kbps,
    Opus96Kbps,
    Opus128Kbps,
    Original,
    Wav
}

impl DownloadFormat {
    /// DownloadFormat is a more user-facing abstraction over AudioFormat,
    /// but when we go towards transcoding etc. we "downcast" it into the
    /// more generic, internal AudioFormat representation.
    pub fn as_audio_format(&self) -> AudioFormat {
        match self {
            DownloadFormat::Aac => AudioFormat::Aac,
            DownloadFormat::Aiff => AudioFormat::Aiff,
            DownloadFormat::Alac => AudioFormat::Alac,
            DownloadFormat::Flac => AudioFormat::Flac,
            DownloadFormat::Mp3VbrV0 => AudioFormat::Mp3VbrV0,
            DownloadFormat::OggVorbis => AudioFormat::OggVorbis,
            DownloadFormat::Opus48Kbps => AudioFormat::Opus48Kbps,
            DownloadFormat::Opus96Kbps => AudioFormat::Opus96Kbps,
            DownloadFormat::Opus128Kbps => AudioFormat::Opus128Kbps,
            DownloadFormat::Original => AudioFormat::Original,
            DownloadFormat::Wav => AudioFormat::Wav
        }
    }

    pub fn from_key(key: &str) -> Option<DownloadFormat> {
        match key {
            "aac" => Some(DownloadFormat::Aac),
            "aiff" => Some(DownloadFormat::Aiff),
            "alac" => Some(DownloadFormat::Alac),
            "flac" => Some(DownloadFormat::Flac),
            "mp3" => Some(DownloadFormat::Mp3VbrV0),
            "ogg_vorbis" => Some(DownloadFormat::OggVorbis),
            "opus_48" => Some(DownloadFormat::Opus48Kbps),
            "opus_96" => Some(DownloadFormat::Opus96Kbps),
            "opus" | "opus_128" => Some(DownloadFormat::Opus128Kbps),
            "original" => Some(DownloadFormat::Original),
            "wav" => Some(DownloadFormat::Wav),
            _ =>  None
        }
    }

    pub fn is_lossless(
        &self,
        source_format_family: AudioFormatFamily
    ) -> bool {
        match self {
            DownloadFormat::Aac |
            DownloadFormat::Mp3VbrV0 |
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

    pub fn key(&self) -> &'static str {
        match self {
            DownloadFormat::Aac => "aac",
            DownloadFormat::Aiff => "aiff",
            DownloadFormat::Alac => "alac",
            DownloadFormat::Flac => "flac",
            DownloadFormat::Mp3VbrV0 => "mp3",
            DownloadFormat::OggVorbis => "ogg_vorbis",
            DownloadFormat::Opus48Kbps => "opus_48",
            DownloadFormat::Opus96Kbps => "opus_96",
            DownloadFormat::Opus128Kbps => "opus_128",
            DownloadFormat::Original => "original",
            DownloadFormat::Wav => "wav"
        }
    }

    /// A more verbose, user-facing description
    pub fn user_label(&self) -> &str {
        match self {
            DownloadFormat::Aac => "AAC",
            DownloadFormat::Aiff => "AIFF",
            DownloadFormat::Alac => "ALAC",
            DownloadFormat::Flac => "FLAC",
            DownloadFormat::Mp3VbrV0 => "MP3",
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
            DownloadFormat::Mp3VbrV0 => "MP3",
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
