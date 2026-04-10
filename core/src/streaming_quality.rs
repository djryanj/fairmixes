// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::AudioFormat;

/// Used to store the streaming quality configuration per release.
/// During processing this enum is also called upon to obtain the
/// concrete audio formats needed for a certain streaming quality.
#[derive(Clone, Copy, Debug)]
pub enum StreamingQuality {
    Frugal,
    Original,
    Standard
}

impl StreamingQuality {
    pub const ALL_KEYS: [&'static str; 3] = [
        "frugal",
        "original",
        "standard"
    ];

    /// Returns both streaming formats (we always render two) for iteration.
    /// [0] is the primary format (opus) which we preferentially offer for
    /// streaming through the website. [1] is the secondary format(mp3) which
    /// serves as a compatibility fallback for streaming through the website,
    /// but is used as the (only) format for podcast rss provision, as opus
    /// is not all supported in that context.
    pub fn formats(&self) -> Vec<AudioFormat> {
        match self {
            StreamingQuality::Frugal => vec![
                AudioFormat::Opus48Kbps,
                AudioFormat::Mp3VbrV7
            ],
            StreamingQuality::Original => vec![
                AudioFormat::Original
            ],
            StreamingQuality::Standard => vec![
                AudioFormat::Opus96Kbps,
                AudioFormat::Mp3VbrV5
            ]
        }
    }

    pub fn key(&self) -> &'static str {
        match self {
            StreamingQuality::Frugal => "frugal",
            StreamingQuality::Original => "original",
            StreamingQuality::Standard => "standard"
        }
    }
}

impl Default for StreamingQuality {
    fn default() -> StreamingQuality {
        StreamingQuality::Standard
    }
}

impl TryFrom<&str> for StreamingQuality {
    type Error = ();

    fn try_from(key: &str) -> Result<StreamingQuality, ()> {
        match key {
            "frugal" => Ok(StreamingQuality::Frugal),
            "original" => Ok(StreamingQuality::Original),
            "standard" => Ok(StreamingQuality::Standard),
            _ => Err(())
        }
    }
}
