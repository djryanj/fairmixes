// SPDX-FileCopyrightText: 2026 fairmixes contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use crate::{Context, decode::ffmpeg};

use super::{AudioMeta, compute_peaks};

pub fn extract(context: &Context, path: &Path) -> Result<(AudioMeta, Vec<u8>), String> {
    let ffmpeg_executable = context
        .ffmpeg
        .as_ref()
        .ok_or("ffmpeg is required to read .m4a files, but it was not found")?;

    let decode_result = ffmpeg::decode(ffmpeg_executable, path)?;

    let audio_meta = AudioMeta {
        channels: decode_result.channels,
        duration_seconds: decode_result.duration,
        sample_rate: decode_result.sample_rate
    };

    let peaks = compute_peaks(decode_result, 320);

    Ok((audio_meta, peaks))
}
