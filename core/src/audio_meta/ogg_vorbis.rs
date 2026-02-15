// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use crate::decode::ogg_vorbis;

use super::{AudioMeta, compute_peaks};

pub fn extract(path: &Path) -> Result<(AudioMeta, Vec<u8>), String> {
    match ogg_vorbis::decode(path) {
        Ok(decode_result) => {
            let audio_meta = AudioMeta {
                channels: decode_result.channels,
                duration_seconds: decode_result.duration,
                sample_rate: decode_result.sample_rate
            };

            let peaks = compute_peaks(decode_result, 320);

            Ok((audio_meta, peaks))
        }
        Err(err) => Err(err)
    }
}
