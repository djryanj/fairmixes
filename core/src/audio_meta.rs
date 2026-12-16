// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use serde_derive::{Serialize, Deserialize};

use crate::{
    AudioFormatFamily,
    Context,
    DecodeResult,
    Processing,
    ProcessingMessageCategory,
    Reporter
};

mod aiff;
mod alac;
mod ffmpeg;
mod flac;
mod mp3;
mod ogg_vorbis;
mod opus;
mod wav;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AudioMeta {
    pub channels: u16,
    pub duration_seconds: f32,
    pub sample_rate: u32
}

impl AudioMeta {
    pub fn extract<R: Reporter>(
        context: &Context,
        format_family: AudioFormatFamily,
        processing: &Processing<R>,
        relative_path: &Path
    ) -> Result<(AudioMeta, Vec<u8>), String> {
        let message = format!("{:?} (Decoding and peak generation)", relative_path);
        processing.report(ProcessingMessageCategory::AudioAnalysis, message);

        let absolute_path = context.site_dir.join(relative_path);

        match format_family {
            // An .m4a holds AAC or ALAC; no decoder compiled in here reads AAC, so ffmpeg does
            // both. A bare .alac file keeps its own decoder.
            AudioFormatFamily::Aac => ffmpeg::extract(context, &absolute_path),
            AudioFormatFamily::Aiff => aiff::extract(&absolute_path),
            AudioFormatFamily::Alac if is_m4a(relative_path) => ffmpeg::extract(context, &absolute_path),
            AudioFormatFamily::Alac => alac::extract(&absolute_path),
            AudioFormatFamily::Flac => flac::extract(&absolute_path),
            AudioFormatFamily::Mp3 => mp3::extract(&absolute_path),
            AudioFormatFamily::OggVorbis => ogg_vorbis::extract(&absolute_path),
            AudioFormatFamily::Opus => opus::extract(&absolute_path),
            AudioFormatFamily::Wav => wav::extract(&absolute_path),
        }
    }
}

fn is_m4a(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("m4a"))
}

/// Takes interleaved samples and applies the following processing:
/// - Determine the largest absolute amplitude among all samples, throughout all channels
/// - Group every [n] samples into a window, for which the average positive and negative amplitude is stored
/// - Determine the largest absolute average amplitude among all calculated windows
/// - For all windows the averaged amplitudes are now upscaled again so that the maximum absolute window amplitude
///   is identical to the largest absolute amplitude found in all discrete samples
fn compute_peaks(
    decode_result: DecodeResult,
    num_peaks: u32
) -> Vec<u8> {
    let window_size = decode_result.samples.len() / num_peaks as usize;

    // The decode results contain signed amplitudes (-1.0 to +1.0), but within this
    // function we only use the absolute amplitude (0.0 to +1.0). Consider any
    // mention of amplitude to mean absolute amplitude.

    let mut averaged_window_amplitudes = Vec::with_capacity(num_peaks as usize);

    let mut discrete_max_amplitude: f32 = 0.0;

    let mut window_max_amplitude: f32 = 0.0;
    let mut window_sample_count = 0;
    let mut window_summed_amplitude = 0.0;

    for signed_amplitude in decode_result.samples {
        // Here we briefly have signed amplitude (-1.0 to +1.0), but
        // immediately convert to absolute for our processing
        let amplitude = signed_amplitude.abs();

        discrete_max_amplitude = discrete_max_amplitude.max(amplitude);

        if window_sample_count > window_size {
            let average_window_amplitude = window_summed_amplitude / window_sample_count as f32;

            window_max_amplitude = window_max_amplitude.max(average_window_amplitude);

            averaged_window_amplitudes.push(average_window_amplitude);

            window_sample_count = 0;
            window_summed_amplitude = 0.0;
        }

        window_summed_amplitude += amplitude;
        window_sample_count += 1;
    }

    // Decoding from lossy codecs can produce samples that slightly overshoot
    // the nominal -1.0 to +1.0 range for samples. Although we aim to clamp
    // these outliers at decoding time, we still cover the eventuality of
    // possible overshoots by clamping the max amplitude we target for in our
    // upscale factor (below) to the nominal absolute 0.0 to 1.0 amplitude
    // range we require.
    let limited_discrete_max_amplitude = discrete_max_amplitude.min(1.0);

    // This is our own upscale factor by which we adjust each averaged window
    // amplitude in order to achieve more "saturated" (wider-ranged) peak
    // dynamics
    let upscale_factor = limited_discrete_max_amplitude / window_max_amplitude;

    // Here we increase the upscale factor to additionally scale the value
    // range from the nominal 0.0 to 1.0 float range to our final 0 to 255 u8
    // range
    let u8_adjusted_upscale_factor = upscale_factor * 255.0;

    averaged_window_amplitudes
        .iter()
        .map(|average_window_amplitude| {
            (average_window_amplitude * u8_adjusted_upscale_factor) as u8
        })
        // We also experimented with log2/log10 variants, but these are unused right now:
        // .map(|average_window_amplitude| (average_window_amplitude * 2.0 + 1.0).log2() * upscale_factor)
        // .map(|average_window_amplitude| (average_window_amplitude * 10.0 + 1.0).log10() * upscale_factor)
        .collect()
}
