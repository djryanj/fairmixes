// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Ordering;
use std::ops::RangeInclusive;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{
    Audio,
    AudioFormat,
    AudioFormatFamily,
    SortDirection
};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcAudio {
    pub assets: Vec<ProcAudioAsset>,
    pub duration: f32,
    pub peaks: Vec<u8>,
    pub streamable: bool
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcAudioAsset {
    pub download: bool,
    pub format: ProcAudioFormat,
    pub key: String,
    pub path: PathBuf,
    pub size: u64,
    pub stream: bool
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub enum ProcAudioFormat {
    Aac,
    Aiff,
    Alac,
    Flac,
    Mp3 {
        bitrate: Option<RangeInclusive<u16>>
    },
    OggVorbis,
    Opus {
        bitrate: Option<RangeInclusive<u16>>
    },
    Wav
}

impl ProcAudioAsset {
    /// Returns the extension without the leading dot, for instance "mp3"
    /// or "wav"
    pub fn extension(&self) -> &str {
        self.path
            .extension()
            .unwrap()
            .to_str()
            .unwrap()
    }

    /// Maps a Vec of download formats to a tuple ...
    /// - .0 => the original format
    /// - .1 => boolean saying whether the format is recommended
    pub fn with_recommendation(
        audio_assets: &[ProcAudioAsset]
    ) -> Vec<(&ProcAudioAsset, bool)> {
        let mut recommendation_given = false;

        audio_assets
            .iter()
            .map(|audio_asset| {
                if !recommendation_given && audio_asset.format.recommended_download() {
                    recommendation_given = true;
                    (audio_asset, true)
                } else {
                    (audio_asset, false)
                }
            })
            .collect()
    }
}

impl ProcAudioFormat {
    pub fn cmp_download_rank(
        a: &ProcAudioFormat,
        b: &ProcAudioFormat,
        direction: SortDirection
    ) -> Ordering {
        let ordering = a.download_rank().cmp(&b.download_rank());
        direction.orient(ordering)
    }

    // TODO: Implement this as cmp(a, b) function that also compares the
    // bitrate ranges when the format is the same
    pub fn download_rank(&self) -> u8 {
        match self {
            ProcAudioFormat::Opus { .. } => 1,
            ProcAudioFormat::Mp3 { .. } => 2,
            ProcAudioFormat::OggVorbis => 3,
            ProcAudioFormat::Flac => 4,
            ProcAudioFormat::Alac => 5,
            ProcAudioFormat::Aac => 5,
            ProcAudioFormat::Wav => 6,
            ProcAudioFormat::Aiff => 7
        }
    }

    pub fn family(&self) -> AudioFormatFamily {
        match self {
            ProcAudioFormat::Aac => AudioFormatFamily::Aac,
            ProcAudioFormat::Aiff => AudioFormatFamily::Aiff,
            ProcAudioFormat::Alac => AudioFormatFamily::Alac,
            ProcAudioFormat::Flac => AudioFormatFamily::Flac,
            ProcAudioFormat::Mp3 { .. } => AudioFormatFamily::Mp3,
            ProcAudioFormat::OggVorbis => AudioFormatFamily::OggVorbis,
            ProcAudioFormat::Opus { .. } => AudioFormatFamily::Opus,
            ProcAudioFormat::Wav => AudioFormatFamily::Wav
        }
    }

    pub fn from(
        audio: &Audio,
        audio_format: AudioFormat
    ) -> ProcAudioFormat {
        match audio_format {
            AudioFormat::Aac => ProcAudioFormat::Aac,
            AudioFormat::Aiff => ProcAudioFormat::Aiff,
            AudioFormat::Alac => ProcAudioFormat::Alac,
            AudioFormat::Flac => ProcAudioFormat::Flac,
            AudioFormat::Mp3VbrV0 => {
                // V0 equals VBR 220-260 KB/s
                // (see https://trac.ffmpeg.org/wiki/Encode/MP3)
                ProcAudioFormat::Mp3 {
                    bitrate: Some(220..=260)
                }
            }
            AudioFormat::Mp3VbrV5 => {
                // V5 equals VBR 120-150 KB/s
                // (see https://trac.ffmpeg.org/wiki/Encode/MP3)
                ProcAudioFormat::Mp3 {
                    bitrate: Some(120..=150)
                }
            }
            AudioFormat::Mp3VbrV7 => {
                // V7 equals VBR 80-120 KB/s
                // (see https://trac.ffmpeg.org/wiki/Encode/MP3)
                ProcAudioFormat::Mp3 {
                    bitrate: Some(80..=120)
                }
            }
            AudioFormat::OggVorbis => ProcAudioFormat::OggVorbis,
            AudioFormat::Opus48Kbps => {
                ProcAudioFormat::Opus {
                    bitrate: Some(48..=48)
                }
            }
            AudioFormat::Opus96Kbps => {
                ProcAudioFormat::Opus {
                    bitrate: Some(96..=96)
                }
            }
            AudioFormat::Opus128Kbps => {
                ProcAudioFormat::Opus {
                    bitrate: Some(128..=128)
                }
            }
            AudioFormat::Original => {
                // For user-supplied original formats we do a rough mapping
                // based on the audio format only (until we implement more
                // fine-grained inspection during decoding).
                match audio.format_family {
                    AudioFormatFamily::Aac => ProcAudioFormat::Aac,
                    AudioFormatFamily::Aiff => ProcAudioFormat::Aiff,
                    AudioFormatFamily::Alac => ProcAudioFormat::Alac,
                    AudioFormatFamily::Flac => ProcAudioFormat::Flac,
                    AudioFormatFamily::Mp3 => ProcAudioFormat::Mp3 { bitrate: None },
                    AudioFormatFamily::OggVorbis => ProcAudioFormat::OggVorbis,
                    AudioFormatFamily::Opus => ProcAudioFormat::Opus { bitrate: None },
                    AudioFormatFamily::Wav => ProcAudioFormat::Wav
                }
            }
            AudioFormat::Wav => ProcAudioFormat::Wav
        }
    }

    /// Two formats can be merged when they are the same format family. If the
    /// bitrate ranges diverge between the two, the range of the format being
    /// merged into is expanded to cover both ranges.
    pub fn merge(
        &mut self,
        other: &ProcAudioFormat
    ) -> bool {
        match (self, other) {
            (ProcAudioFormat::Aac, ProcAudioFormat::Aac) => true,
            (ProcAudioFormat::Aiff, ProcAudioFormat::Aiff) => true,
            (ProcAudioFormat::Alac, ProcAudioFormat::Alac) => true,
            (ProcAudioFormat::Flac, ProcAudioFormat::Flac) => true,
            (
                ProcAudioFormat::Mp3 { bitrate },
                ProcAudioFormat::Mp3 { bitrate: other_bitrate }
            ) => {
                if let (Some(bitrate), Some(other_bitrate)) = (bitrate.as_mut(), other_bitrate) {
                    let merged_lowest_bitrate = *bitrate.start().min(other_bitrate.start());
                    let merged_highest_bitrate = *bitrate.end().max(other_bitrate.end());

                    *bitrate = merged_lowest_bitrate..=merged_highest_bitrate;
                } else {
                    *bitrate = None;
                }

                true
            }
            (ProcAudioFormat::OggVorbis, ProcAudioFormat::OggVorbis) => true,
            (
                ProcAudioFormat::Opus { bitrate },
                ProcAudioFormat::Opus { bitrate: other_bitrate }
            ) => {
                if let (Some(bitrate), Some(other_bitrate)) = (bitrate.as_mut(), other_bitrate) {
                    let merged_lowest_bitrate = *bitrate.start().min(other_bitrate.start());
                    let merged_highest_bitrate = *bitrate.end().max(other_bitrate.end());

                    *bitrate = merged_lowest_bitrate..=merged_highest_bitrate;
                } else {
                    *bitrate = None;
                }

                true
            }
            (ProcAudioFormat::Wav, ProcAudioFormat::Wav) => true,
            _ => false
        }
    }

    pub fn recommended_download(&self) -> bool {
        match self {
            ProcAudioFormat::Aac |   // non-free technology
            ProcAudioFormat::Aiff |  // wasteful
            ProcAudioFormat::Wav     // wasteful
                => false,
            ProcAudioFormat::Alac |
            ProcAudioFormat::Flac |
            ProcAudioFormat::Mp3 { .. } |
            ProcAudioFormat::OggVorbis |
            ProcAudioFormat::Opus { .. }
                => true
        }
    }

    /// The mime type that is used for the <source> tag in the streaming player.
    ///
    /// References for opus:
    /// https://datatracker.ietf.org/doc/html/rfc7845#section-9
    /// https://developer.mozilla.org/en-US/docs/Web/HTML/Element/audio#audio_with_multiple_source_elements
    pub fn source_type(&self) -> &str {
        match self {
            ProcAudioFormat::Aac => "audio/mp4",
            ProcAudioFormat::Aiff => "audio/aiff",
            ProcAudioFormat::Alac => "audio/mp4",
            ProcAudioFormat::Flac => "audio/flac",
            ProcAudioFormat::Mp3 { .. } => "audio/mpeg",
            ProcAudioFormat::OggVorbis => "audio/ogg",
            ProcAudioFormat::Opus { .. } => "audio/ogg; codecs=opus",
            ProcAudioFormat::Wav => "audio/wav"
        }
    }

    /// A more verbose, user-facing description (e.g. for a download button)
    pub fn user_label(&self) -> String {
        match self {
            ProcAudioFormat::Aac => String::from("AAC"),
            ProcAudioFormat::Aiff => String::from("AIFF"),
            ProcAudioFormat::Alac => String::from("ALAC"),
            ProcAudioFormat::Flac => String::from("FLAC"),
            ProcAudioFormat::Mp3 { bitrate } => {
                match bitrate {
                    Some(range) => {
                        let lowest_bitrate = range.start();
                        let highest_bitrate = range.end();

                        if lowest_bitrate == highest_bitrate {
                            format!("MP3 {lowest_bitrate}Kbps")
                        } else {
                            format!("MP3 {lowest_bitrate}-{highest_bitrate}Kbps")
                        }
                    }
                    None => String::from("MP3")
                }
            }
            ProcAudioFormat::OggVorbis => String::from("Ogg Vorbis"),
            ProcAudioFormat::Opus { bitrate } => {
                match bitrate {
                    Some(range) => {
                        let lowest_bitrate = range.start();
                        let highest_bitrate = range.end();

                        if lowest_bitrate == highest_bitrate {
                            format!("Opus {lowest_bitrate}Kbps")
                        } else {
                            format!("Opus {lowest_bitrate}-{highest_bitrate}Kbps")
                        }
                    }
                    None => String::from("Opus")
                }
            }
            ProcAudioFormat::Wav => String::from("WAV")
        }
    }

    /// Maps a Vec of download formats to a tuple ...
    /// - .0 => the original format
    /// - .1 => boolean saying whether the format is recommended
    pub fn with_recommendation<'a>(
        formats: &[&'a ProcAudioFormat]
    ) -> Vec<(&'a ProcAudioFormat, bool)> {
        let mut recommendation_given = false;

        formats
            .into_iter()
            .map(|format| {
                if !recommendation_given && format.recommended_download() {
                    recommendation_given = true;
                    (*format, true)
                } else {
                    (*format, false)
                }
            })
            .collect()
    }
}
