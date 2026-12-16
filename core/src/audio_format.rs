// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-FileCopyrightText: 2023 Deborah Pickett
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};

use serde_derive::{Deserialize, Serialize};

use crate::{
    AudioFormatFamily,
    AudioView
};

/// Most generic/low-level audio format representation we use,
/// representing both download and streaming formats at a more
/// technical level.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum AudioFormat {
    Aac,
    Aiff,
    Alac,
    Flac,
    /// VBR 220-260 KB/s (see https://trac.ffmpeg.org/wiki/Encode/MP3)
    Mp3VbrV0,
    /// VBR 120-150 KB/s (see https://trac.ffmpeg.org/wiki/Encode/MP3)
    Mp3VbrV5,
    /// VBR 80-120 KB/s (see https://trac.ffmpeg.org/wiki/Encode/MP3)
    Mp3VbrV7,
    OggVorbis,
    Opus48Kbps,
    Opus96Kbps,
    Opus128Kbps,
    Original,
    Wav
}

impl AudioFormat {
    /// Returns the extension without the leading dot, for instance "mp3"
    /// or "wav"
    pub fn extension<'a>(&'a self, audio: &'a AudioView) -> &'a str {
        match self {
            // MP4, not raw ADTS (which is what the extension "aac" means): ADTS has no index to seek by.
            AudioFormat::Aac => "m4a",
            AudioFormat::Aiff => "aiff",
            AudioFormat::Alac => "m4a",
            AudioFormat::Flac => "flac",
            AudioFormat::Mp3VbrV0 |
            AudioFormat::Mp3VbrV5 |
            AudioFormat::Mp3VbrV7 => "mp3",
            AudioFormat::OggVorbis => "ogg",
            AudioFormat::Opus48Kbps |
            AudioFormat::Opus96Kbps |
            AudioFormat::Opus128Kbps => "opus",
            AudioFormat::Original => audio.extension(),
            AudioFormat::Wav => "wav"
        }
    }

    pub fn family(&self, source_format_family: AudioFormatFamily) -> AudioFormatFamily {
        match self {
            AudioFormat::Aac => AudioFormatFamily::Aac,
            AudioFormat::Aiff => AudioFormatFamily::Aiff,
            AudioFormat::Alac => AudioFormatFamily::Alac,
            AudioFormat::Flac => AudioFormatFamily::Flac,
            AudioFormat::Mp3VbrV0 |
            AudioFormat::Mp3VbrV5 |
            AudioFormat::Mp3VbrV7 => AudioFormatFamily::Mp3,
            AudioFormat::OggVorbis => AudioFormatFamily::OggVorbis,
            AudioFormat::Opus48Kbps |
            AudioFormat::Opus96Kbps |
            AudioFormat::Opus128Kbps => AudioFormatFamily::Opus,
            AudioFormat::Original => source_format_family,
            AudioFormat::Wav => AudioFormatFamily::Wav
        }
    }

    /// The faircamp renderer puts each format into its own directory in order
    /// to avoid filename collisions, and this returns the key that's used as
    /// the dirname for each format.
    pub fn key(&self) -> &'static str {
        match self {
            AudioFormat::Aac => "aac",
            AudioFormat::Aiff => "aiff",
            AudioFormat::Alac => "alac",
            AudioFormat::Flac => "flac",
            AudioFormat::Mp3VbrV0 => "mp3-v0",
            AudioFormat::Mp3VbrV5 => "mp3-v5",
            AudioFormat::Mp3VbrV7 => "mp3-v7",
            AudioFormat::OggVorbis => "ogg",
            AudioFormat::Opus48Kbps => "opus-48",
            AudioFormat::Opus96Kbps => "opus-96",
            AudioFormat::Opus128Kbps => "opus-128",
            AudioFormat::Original => "original",
            AudioFormat::Wav => "wav"
        }
    }

    /// Whether we need to do processing (transcoding or just re-encoding) for
    /// this audio format. Currently all formats but `Original` require
    /// processing, but in the future we could conceivably determine whether
    /// the source format is already close enough to the desired target
    /// format and skip processing in these cases (= not doing any processing
    /// at all or falling back to just tag rewriting).
    pub fn requires_processing(&self) -> bool {
        match self {
            AudioFormat::Aac => true,
            AudioFormat::Aiff => true,
            AudioFormat::Alac => true,
            AudioFormat::Flac => true,
            AudioFormat::Mp3VbrV0 => true,
            AudioFormat::Mp3VbrV5 => true,
            AudioFormat::Mp3VbrV7 => true,
            AudioFormat::OggVorbis => true,
            AudioFormat::Opus48Kbps => true,
            AudioFormat::Opus96Kbps => true,
            AudioFormat::Opus128Kbps => true,
            AudioFormat::Original => false,
            AudioFormat::Wav => true
        }
    }
}

impl Display for AudioFormat {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        let text = match self {
            AudioFormat::Aac => "AAC",
            AudioFormat::Aiff => "AIFF",
            AudioFormat::Alac => "ALAC",
            AudioFormat::Flac => "FLAC",
            AudioFormat::Mp3VbrV0 => "MP3 V0",
            AudioFormat::Mp3VbrV5 => "MP3 V5",
            AudioFormat::Mp3VbrV7 => "MP3 V7",
            AudioFormat::OggVorbis => "Ogg Vorbis",
            AudioFormat::Opus48Kbps => "Opus 48",
            AudioFormat::Opus96Kbps => "Opus 96",
            AudioFormat::Opus128Kbps => "Opus 128",
            AudioFormat::Original => "Original",
            AudioFormat::Wav => "WAV"
        };
        
        write!(formatter, "{}", text)
    }
}
