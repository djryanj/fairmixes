// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::f32::consts::TAU;
use std::path::Path;
use std::slice::Iter;

use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use tiny_skia::{
    Color,
    LineCap,
    Paint,
    PathBuilder,
    Pixmap,
    Rect,
    Stroke,
    Transform
};

use crate::{
    Context,
    Processing,
    ProcessingMessageCategory,
    ProceduralCoverAsset,
    ProceduralCoverMutable,
    Reporter,
    Track
};
use crate::util::uid;

enum Brightness {
    Dark,
    Light
}

use Brightness::{Dark, Light};

#[derive(Clone, Copy, Debug, Hash)]
pub enum CoverGenerator {
    BestRillenDark,
    BestRillenLight,
    BlocksDark,
    BlocksLight,
    GlassSplintersDark,
    GlassSplintersLight,
    LovelyTunesDark,
    LovelyTunesLight,
    ScratchyFaintRillenDark,
    ScratchyFaintRillenLight,
    SpaceTimeRuptureDark,
    SpaceTimeRuptureLight
}

/// An iterator for peaks (which are technically Vec<u8> where each peak is in
/// the range 0-255) that returns each peak as f32 in the range 0.0-1.0
pub struct PeakFloatIter<'a> {
    iter: Iter<'a, u8>
}

/// Internally accesses audio_meta on tracks without checking for its
/// existence, hence only run this after audio_meta has been computed for all
/// tracks.
pub fn longest_track_duration_unchecked(tracks: &[&Track]) -> f32 {
    let mut longest_track_duration = 0.0;

    for track in tracks {
        if let Some(audio_view) = &track.audio_view {
            let duration_seconds = {
                let audio_mutable = audio_view.mutable.lock().unwrap();
                audio_mutable.meta.as_ref().unwrap().duration_seconds
            };

            if duration_seconds > longest_track_duration {
                longest_track_duration = duration_seconds;
            }
        }
    }

    longest_track_duration
}

/// Internally accesses audio_meta on tracks without checking for its
/// existence, hence only run this after audio_meta has been computed for all
/// tracks.
pub fn shortest_track_duration_unchecked(tracks: &[&Track]) -> f32 {
    let mut shortest_track_duration = f32::INFINITY;

    for track in tracks {
        if let Some(audio_view) = &track.audio_view {
            let duration_seconds = {
                let audio_mutable = audio_view.mutable.lock().unwrap();
                audio_mutable.meta.as_ref().unwrap().duration_seconds
            };

            if duration_seconds < shortest_track_duration {
                shortest_track_duration = duration_seconds;
            }
        }
    }

    shortest_track_duration
}

impl CoverGenerator {
    pub const ALL_KEYS: [&'static str; 12] = [
        "best_rillen_dark",
        "best_rillen_light",
        "blocks_dark",
        "blocks_light",
        "glass_splinters_dark",
        "glass_splinters_light",
        "lovely_tunes_dark",
        "lovely_tunes_light",
        "scratchy_faint_rillen_dark",
        "scratchy_faint_rillen_light",
        "space_time_rupture_dark",
        "space_time_rupture_light"
    ];

    pub fn generate<R: Reporter>(
        &self,
        context: &Context,
        processing: &Processing<R>,
        signature: u64,
        title: &str,
        tracks: &[&Track]
    ) -> ProceduralCoverMutable {
        let generator_name = self.name();

        let generate_for_size = |edge_size: u32| -> ProceduralCoverAsset {
            let message = format!("Procedural Cover for {title} in the style '{generator_name}' at {edge_size} pixel edge size");
            processing.report(ProcessingMessageCategory::ImageGeneration, message);

            let filename = format!("{}.png", uid());
            let output_path = context.cache_dir.join(&filename);

            match self {
                CoverGenerator::BestRillenDark => CoverGenerator::generate_best_rillen(Dark, edge_size, &output_path, tracks),
                CoverGenerator::BestRillenLight => CoverGenerator::generate_best_rillen(Light, edge_size, &output_path, tracks),
                CoverGenerator::BlocksDark => CoverGenerator::generate_blocks(Dark, edge_size, &output_path, signature, tracks),
                CoverGenerator::BlocksLight => CoverGenerator::generate_blocks(Light, edge_size, &output_path, signature, tracks),
                CoverGenerator::GlassSplintersDark => CoverGenerator::generate_glass_splinters(Dark, edge_size, &output_path, tracks),
                CoverGenerator::GlassSplintersLight => CoverGenerator::generate_glass_splinters(Light, edge_size, &output_path, tracks),
                CoverGenerator::LovelyTunesDark => CoverGenerator::generate_lovely_tunes(Dark, edge_size, &output_path, tracks),
                CoverGenerator::LovelyTunesLight => CoverGenerator::generate_lovely_tunes(Light, edge_size, &output_path, tracks),
                CoverGenerator::ScratchyFaintRillenDark => CoverGenerator::generate_scratchy_faint_rillen(Dark, edge_size, &output_path, tracks),
                CoverGenerator::ScratchyFaintRillenLight => CoverGenerator::generate_scratchy_faint_rillen(Light, edge_size, &output_path, tracks),
                CoverGenerator::SpaceTimeRuptureDark => CoverGenerator::generate_space_time_rupture(Dark, edge_size, &output_path, tracks),
                CoverGenerator::SpaceTimeRuptureLight => CoverGenerator::generate_space_time_rupture(Light, edge_size, &output_path, tracks)
            }

            ProceduralCoverAsset::new(context, filename)
        };

        let asset_720 = generate_for_size(720);
        let asset_480 = generate_for_size(480);
        let asset_240 = generate_for_size(240);
        let asset_120 = generate_for_size(120);

        ProceduralCoverMutable {
            asset_120,
            asset_240,
            asset_480,
            asset_720,
            marked_stale: None
        }
    }

    fn generate_best_rillen(
        brightness: Brightness,
        edge_size: u32,
        file_path: &Path,
        tracks: &[&Track]
    ) {
        let longest_track_duration = longest_track_duration_unchecked(tracks);

        let edge_center = edge_size as f32 / 2.0;
        let radius = edge_size as f32 / 3.0;

        let fill_lightness = if matches!(brightness, Dark) { 0.2 } else { 0.8 };
        let stroke_lightness = if matches!(brightness, Dark) { 1.0 } else { 0.0 };

        let fill_color = Color::from_rgba(fill_lightness, fill_lightness, fill_lightness, 1.0).unwrap();
        let mut stroke_color = Color::from_rgba(stroke_lightness, stroke_lightness, stroke_lightness, 1.0).unwrap();

        let mut paint = Paint::default();
        paint.anti_alias = true;

        let mut pixmap = Pixmap::new(edge_size, edge_size).unwrap();
        pixmap.fill(fill_color);

        let mut stroke = Stroke::default();
        stroke.line_cap = LineCap::Round;

        for (track_index, track) in tracks.iter().enumerate() {
            if let Some(audio_view) = &track.audio_view {
                let audio_mutable = audio_view.mutable.lock().unwrap();
                let audio_meta = audio_mutable.meta.as_ref().unwrap();
                let peaks = audio_mutable.peaks.as_ref().unwrap();

                let amplitude_width = radius / tracks.len() as f32;
                let track_arc_range = audio_meta.duration_seconds / longest_track_duration;

                let step = 2;

                let mut previous = None;

                let track_compensation = 0.25 + (1.0 - track_arc_range) / 2.0;

                for (peak_index, peak) in PeakFloatIter::new(peaks).step_by(step).enumerate() {
                    let peak_offset = peak_index as f32 / (peaks.len() - 1) as f32 * step as f32 * -1.0; // 0-1

                    let x_vector = ((track_compensation + peak_offset * track_arc_range) * TAU).sin();
                    let y_vector = ((track_compensation + peak_offset * track_arc_range) * TAU).cos();

                    let x = edge_center + ((tracks.len() - 1 - track_index) as f32 * amplitude_width + peak * 0.3 * amplitude_width) * x_vector;
                    let y = edge_center + ((tracks.len() - 1 - track_index) as f32 * amplitude_width + peak * 0.3 * amplitude_width) * y_vector;

                    if let Some((x_prev, y_prev)) = previous {
                        let path = {
                            let mut path_builder = PathBuilder::new();
                            path_builder.move_to(x_prev, y_prev);
                            path_builder.line_to(x, y);
                            path_builder.finish().unwrap()
                        };

                        stroke_color.set_alpha(peak);
                        paint.set_color(stroke_color);

                        stroke.width = peak * (edge_size as f32 / 400.0);

                        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
                    }

                    previous = Some((x, y));
                }
            }
        }

        pixmap.save_png(file_path).unwrap();
    }

    fn generate_blocks(
        brightness: Brightness,
        edge_size: u32,
        file_path: &Path,
        signature: u64,
        _tracks: &[&Track]
    ) {
        let block_lightness = if matches!(brightness, Dark) { 1.0 } else { 0.0 };
        let fill_lightness = if matches!(brightness, Dark) { 0.2 } else { 0.8 };

        let mut block_color = Color::from_rgba(block_lightness, block_lightness, block_lightness, 0.0).unwrap();
        let mut fill_color = Color::from_rgba(fill_lightness, fill_lightness, fill_lightness, 1.0).unwrap();

        let mut paint = Paint::default();
        paint.anti_alias = true;

        let mut pixmap = Pixmap::new(edge_size, edge_size).unwrap();
        pixmap.fill(fill_color);

        let mut rng = ChaCha8Rng::seed_from_u64(signature);

        let squares = 6;
        let square_edge_size = edge_size as f32 / squares as f32;

        for horizontal_index in 0..squares {
            for vertical_index in 0..squares {
                let alpha = rng.random_range(0.0..0.5);

                block_color.set_alpha(alpha);

                paint.set_color(block_color);

                let rect = Rect::from_xywh(
                    horizontal_index as f32 * square_edge_size,
                    vertical_index as f32 * square_edge_size,
                    square_edge_size,
                    square_edge_size
                ).unwrap();

                pixmap.fill_rect(
                    rect,
                    &paint,
                    Transform::identity(),
                    None
                );
            }
        }

        pixmap.save_png(file_path).unwrap();
    }

    fn generate_glass_splinters(
        brightness: Brightness,
        edge_size: u32,
        file_path: &Path,
        tracks: &[&Track]
    ) {
        let edge_center = edge_size as f32 / 2.0;

        let fill_lightness = if matches!(brightness, Dark) { 0.2 } else { 0.8 };
        let stroke_lightness = if matches!(brightness, Dark) { 1.0 } else { 0.0 };

        let fill_color = Color::from_rgba(fill_lightness, fill_lightness, fill_lightness, 1.0).unwrap();
        let stroke_color = Color::from_rgba(stroke_lightness, stroke_lightness, stroke_lightness, 1.0).unwrap();

        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.set_color(stroke_color);

        let mut pixmap = Pixmap::new(edge_size, edge_size).unwrap();
        pixmap.fill(fill_color);

        let mut stroke = Stroke::default();
        stroke.line_cap = LineCap::Round;
        stroke.width = edge_size as f32 / 400.0;

        let total_duration: f32 = tracks
            .iter()
            .map(|track| {
                if let Some(audio_view) = &track.audio_view {
                    let audio_mutable = audio_view.mutable.lock().unwrap();
                    audio_mutable.meta.as_ref().unwrap().duration_seconds
                } else {
                    0.0
                }
            })
            .sum();

        let shortest_track_duration = shortest_track_duration_unchecked(tracks);

        let mut gap_arc = 0.02;

        let min_gap_arc = (shortest_track_duration / total_duration) / 2.0;
        if min_gap_arc < gap_arc {
            gap_arc = min_gap_arc;
        }

        let mut track_offset = 0.0;
        for track in tracks {
            if let Some(audio_view) = &track.audio_view {
                let audio_mutable = audio_view.mutable.lock().unwrap();
                let audio_meta = audio_mutable.meta.as_ref().unwrap();
                let peaks = audio_mutable.peaks.as_ref().unwrap();

                let mut path_builder = PathBuilder::new();

                let track_arc_range = audio_meta.duration_seconds / total_duration;

                let step = 4;

                for (peak_index, peak) in PeakFloatIter::new(peaks).step_by(step).enumerate() {
                    let peak_offset = peak_index as f32 / (peaks.len() - 1) as f32 * step as f32; // 0-1

                    let x_vector = ((track_offset + peak_offset * (track_arc_range - gap_arc)) * TAU).sin();
                    let y_vector = ((track_offset + peak_offset * (track_arc_range - gap_arc) + 0.25) * TAU).sin(); // TODO: Use cos (also elsewhere)

                    let x = edge_center + (edge_size as f32 / 6.0 + (1.0 - peak) * edge_size as f32 / 3.5) * x_vector;
                    let y = edge_center + (edge_size as f32 / 6.0 + (1.0 - peak) * edge_size as f32 / 3.5) * y_vector;

                    if peak_index == 0 {
                        path_builder.move_to(x, y);
                    } else {
                        path_builder.line_to(x, y);
                    };
                }

                let path = path_builder.finish().unwrap();

                pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);

                track_offset += track_arc_range;
            }
        }

        pixmap.save_png(file_path).unwrap();
    }

    fn generate_lovely_tunes(
        brightness: Brightness,
        edge_size: u32,
        file_path: &Path,
        tracks: &[&Track]
    ) {
        let longest_track_duration = longest_track_duration_unchecked(tracks);

        let edge_center = edge_size as f32 / 2.0;
        let radius = edge_size as f32 / 3.0;

        let fill_lightness = if matches!(brightness, Dark) { 0.2 } else { 0.8 };
        let stroke_lightness = if matches!(brightness, Dark) { 1.0 } else { 0.0 };

        let fill_color = Color::from_rgba(fill_lightness, fill_lightness, fill_lightness, 1.0).unwrap();
        let stroke_color = Color::from_rgba(stroke_lightness, stroke_lightness, stroke_lightness, 1.0).unwrap();

        let mut pixmap = Pixmap::new(edge_size, edge_size).unwrap();
        pixmap.fill(fill_color);

        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.set_color(stroke_color);

        let mut stroke = Stroke::default();
        stroke.line_cap = LineCap::Round;

        for (track_index, track) in tracks.iter().enumerate() {
            if let Some(audio_view) = &track.audio_view {
                let audio_mutable = audio_view.mutable.lock().unwrap();
                let audio_meta = audio_mutable.meta.as_ref().unwrap();
                let peaks = audio_mutable.peaks.as_ref().unwrap();

                let amplitude_range = 0.75;
                let amplitude_width = radius * amplitude_range / tracks.len() as f32;
                let track_arc_range = audio_meta.duration_seconds / longest_track_duration;

                let step = 1;

                let mut previous = None;

                let track_compensation = 0.25 + (1.0 - track_arc_range) / 2.0;

                for (peak_index, peak) in PeakFloatIter::new(peaks).step_by(step).enumerate() {
                    let peak_offset = peak_index as f32 / (peaks.len() - 1) as f32 * step as f32 * -1.0; // 0-1

                    let arc_offset = (track_compensation + peak_offset * track_arc_range) * TAU;
                    let amplitude =
                        radius * 0.25 +
                        (tracks.len() - 1 - track_index) as f32 * amplitude_width +
                        (peak * 0.3 * amplitude_width);

                    let x = edge_center + amplitude * arc_offset.sin();
                    let y = edge_center + amplitude * arc_offset.cos();

                    if let Some((x_prev, y_prev)) = previous {
                        let path = {
                            let mut path_builder = PathBuilder::new();
                            path_builder.move_to(x_prev, y_prev);
                            path_builder.line_to(x, y);
                            path_builder.finish().unwrap()
                        };

                        stroke.width = peak * (edge_size as f32 / 400.0);

                        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
                    }

                    previous = Some((x, y));
                }
            }
        }

        pixmap.save_png(file_path).unwrap();
    }

    fn generate_scratchy_faint_rillen(
        brightness: Brightness,
        edge_size: u32,
        file_path: &Path,
        tracks: &[&Track]
    ) {
        let edge_center = edge_size as f32 / 2.0;
        let radius = edge_size as f32 / 3.0;

        let fill_lightness = if matches!(brightness, Dark) { 0.2 } else { 0.8 };
        let stroke_lightness = if matches!(brightness, Dark) { 1.0 } else { 0.0 };

        let fill_color = Color::from_rgba(fill_lightness, fill_lightness, fill_lightness, 1.0).unwrap();
        let stroke_color = Color::from_rgba(stroke_lightness, stroke_lightness, stroke_lightness, 1.0).unwrap();

        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.set_color(stroke_color);

        let mut pixmap = Pixmap::new(edge_size, edge_size).unwrap();
        pixmap.fill(fill_color);

        let mut stroke = Stroke::default();
        stroke.line_cap = LineCap::Round;
        stroke.width = edge_size as f32 / 400.0;

        let longest_track_duration = longest_track_duration_unchecked(tracks);

        for (track_index, track) in tracks.iter().enumerate() {
            if let Some(audio_view) = &track.audio_view {
                let audio_mutable = audio_view.mutable.lock().unwrap();
                let audio_meta = audio_mutable.meta.as_ref().unwrap();
                let peaks = audio_mutable.peaks.as_ref().unwrap();

                let mut path_builder = PathBuilder::new();

                let amplitude_width = radius / tracks.len() as f32;
                let track_arc_range = audio_meta.duration_seconds / longest_track_duration;

                let step = 2;

                for (peak_index, peak) in PeakFloatIter::new(peaks).step_by(step).enumerate() {
                    let peak_offset = peak_index as f32 / (peaks.len() - 1) as f32 * step as f32; // 0-1

                    let x_vector = (peak_offset * track_arc_range * TAU).sin();
                    let y_vector = (peak_offset * track_arc_range * TAU).cos();

                    let x = edge_center + ((tracks.len() - 1 - track_index) as f32 * amplitude_width + peak * amplitude_width) * x_vector;
                    let y = edge_center + ((tracks.len() - 1 - track_index) as f32 * amplitude_width + peak * amplitude_width) * y_vector;

                    if peak_index == 0 {
                        path_builder.move_to(x, y);
                    } else {
                        path_builder.line_to(x, y);
                    };
                }

                let path = path_builder.finish().unwrap();

                pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
            }
        }


        pixmap.save_png(file_path).unwrap();
    }

    fn generate_space_time_rupture(
        brightness: Brightness,
        edge_size: u32,
        file_path: &Path,
        tracks: &[&Track]
    ) {
        let edge_center = edge_size as f32 / 2.0;

        let fill_lightness = if matches!(brightness, Dark) { 0.2 } else { 0.8 };
        let stroke_lightness = if matches!(brightness, Dark) { 1.0 } else { 0.0 };

        let fill_color = Color::from_rgba(fill_lightness, fill_lightness, fill_lightness, 1.0).unwrap();
        let stroke_color = Color::from_rgba(stroke_lightness, stroke_lightness, stroke_lightness, 1.0).unwrap();

        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.set_color(stroke_color);

        let mut pixmap = Pixmap::new(edge_size, edge_size).unwrap();
        pixmap.fill(fill_color);

        let mut stroke = Stroke::default();
        stroke.line_cap = LineCap::Round;
        stroke.width = edge_size as f32 / 400.0;

        let total_duration: f32 = tracks
            .iter()
            .map(|track| {
                if let Some(audio_view) = &track.audio_view {
                    let audio_mutable = audio_view.mutable.lock().unwrap();
                    audio_mutable.meta.as_ref().unwrap().duration_seconds
                } else {
                    0.0
                }
            })
            .sum();

        let shortest_track_duration = shortest_track_duration_unchecked(tracks);

        let longest_track_duration = longest_track_duration_unchecked(tracks);

        let mut track_offset = 0.0;
        for track in tracks {
            if let Some(audio_view) = &track.audio_view {
                let audio_mutable = audio_view.mutable.lock().unwrap();
                let audio_meta = audio_mutable.meta.as_ref().unwrap();
                let peaks = audio_mutable.peaks.as_ref().unwrap();

                let mut path_builder = PathBuilder::new();

                let amplitude_factor = if shortest_track_duration == longest_track_duration {
                    0.0
                } else {
                    (audio_meta.duration_seconds - shortest_track_duration) / (longest_track_duration - shortest_track_duration)
                };
                let track_arc_range = audio_meta.duration_seconds / total_duration;

                let step = 6;

                for (peak_index, peak) in PeakFloatIter::new(peaks).step_by(step).enumerate() {
                    let peak_offset = peak_index as f32 / (peaks.len() - 1) as f32 * step as f32; // 0-1

                    let x_vector = ((track_offset + peak_offset * track_arc_range) * TAU).sin();
                    let y_vector = ((track_offset + peak_offset * track_arc_range + 0.25) * TAU).sin(); // TODO: Use cos (also elsewhere)


                    let x = edge_center + ((edge_size as f32 / 6.0) + (edge_size as f32 / 6.0) * amplitude_factor + (1.0 - peak) * edge_size as f32 / 12.0) * x_vector;
                    let y = edge_center + ((edge_size as f32 / 6.0) + (edge_size as f32 / 6.0) * amplitude_factor + (1.0 - peak) * edge_size as f32 / 12.0) * y_vector;

                    if peak_index == 0 {
                        path_builder.move_to(x, y);
                    } else {
                        path_builder.line_to(x, y);
                    };
                }

                let path = path_builder.finish().unwrap();

                pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);

                track_offset += track_arc_range;
            }
        }

        pixmap.save_png(file_path).unwrap();
    }

    pub fn key(&self) -> &'static str {
        match self {
            CoverGenerator::BestRillenDark => "best_rillen_dark",
            CoverGenerator::BestRillenLight => "best_rillen_light",
            CoverGenerator::BlocksDark => "blocks_dark",
            CoverGenerator::BlocksLight => "blocks_light",
            CoverGenerator::GlassSplintersDark => "glass_splinters_dark",
            CoverGenerator::GlassSplintersLight => "glass_splinters_light",
            CoverGenerator::LovelyTunesDark => "lovely_tunes_dark",
            CoverGenerator::LovelyTunesLight => "lovely_tunes_light",
            CoverGenerator::ScratchyFaintRillenDark => "scratchy_faint_rillen_dark",
            CoverGenerator::ScratchyFaintRillenLight => "scratchy_faint_rillen_light",
            CoverGenerator::SpaceTimeRuptureDark => "space_time_rupture_dark",
            CoverGenerator::SpaceTimeRuptureLight => "space_time_rupture_light"
        }
    }

    pub fn name(&self) -> &str {
        match self {
            CoverGenerator::BestRillenDark => "Beste Rillen (Dark)",
            CoverGenerator::BestRillenLight => "Beste Rillen (Light)",
            CoverGenerator::BlocksDark => "Blocks (Dark)",
            CoverGenerator::BlocksLight => "Blocks (Light)",
            CoverGenerator::GlassSplintersDark => "Glass Splinters (Dark)",
            CoverGenerator::GlassSplintersLight => "Glass Splinters (Light)",
            CoverGenerator::LovelyTunesDark => "Lovely Tunes (Dark)",
            CoverGenerator::LovelyTunesLight => "Lovely Tunes (Light)",
            CoverGenerator::ScratchyFaintRillenDark => "Scratchy Faint Rillen (Dark)",
            CoverGenerator::ScratchyFaintRillenLight => "Scratchy Faint Rillen (Light)",
            CoverGenerator::SpaceTimeRuptureDark => "Space Time Rupture (Dark)",
            CoverGenerator::SpaceTimeRuptureLight => "Space Time Rupture (Light)"
        }
    }
}

impl Default for CoverGenerator {
    fn default() -> CoverGenerator {
        CoverGenerator::LovelyTunesDark
    }
}

impl TryFrom<&str> for CoverGenerator {
    type Error = ();

    fn try_from(key: &str) -> Result<CoverGenerator, ()> {
        match key {
            "best_rillen_dark" => Ok(CoverGenerator::BestRillenDark),
            "best_rillen_light" => Ok(CoverGenerator::BestRillenLight),
            "blocks_dark" => Ok(CoverGenerator::BlocksDark),
            "blocks_light" => Ok(CoverGenerator::BlocksLight),
            "glass_splinters_dark" => Ok(CoverGenerator::GlassSplintersDark),
            "glass_splinters_light" => Ok(CoverGenerator::GlassSplintersLight),
            "lovely_tunes_dark" => Ok(CoverGenerator::LovelyTunesDark),
            "lovely_tunes_light" => Ok(CoverGenerator::LovelyTunesLight),
            "scratchy_faint_rillen_dark" => Ok(CoverGenerator::ScratchyFaintRillenDark),
            "scratchy_faint_rillen_light" => Ok(CoverGenerator::ScratchyFaintRillenLight),
            "space_time_rupture_dark" => Ok(CoverGenerator::SpaceTimeRuptureDark),
            "space_time_rupture_light" => Ok(CoverGenerator::SpaceTimeRuptureLight),
            _ => Err(())
        }
    }
}

impl<'a> PeakFloatIter<'a> {
    fn new(peaks: &'a [u8]) -> PeakFloatIter<'a> {
        let iter = peaks.iter();

        PeakFloatIter {
            iter
        }
    }
}

impl<'a> Iterator for PeakFloatIter<'a> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.iter
            .next()
            .map(|peak_u8| *peak_u8 as f32 / 255.0)
    }
}
