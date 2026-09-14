// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use crate::FFmpeg;

pub struct Context {
    pub build_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub ffmpeg: Option<FFmpeg>,
    pub site_dir: PathBuf
}

impl Context {
       pub fn new(
        build_dir: PathBuf,
        cache_dir: PathBuf,
        site_dir: PathBuf
    ) -> Context {
        let ffmpeg = FFmpeg::locate();

        Context {
            build_dir,
            cache_dir,
            ffmpeg,
            site_dir
        }
    }
}
