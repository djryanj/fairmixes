// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{SUPPORTED_AUDIO_EXTENSIONS, SUPPORTED_IMAGE_EXTENSIONS};

pub fn supported_audio_files_filter_label() -> String {
    let formats = SUPPORTED_AUDIO_EXTENSIONS
        .iter()
        .map(|extension| format!(".{extension}"))
        .collect::<Vec<_>>()
        .join("|");

    format!("Supported audio files ({formats})")
}

pub fn supported_image_files_filter_label() -> String {
    let formats = SUPPORTED_IMAGE_EXTENSIONS
        .iter()
        .map(|extension| format!(".{extension}"))
        .collect::<Vec<_>>()
        .join("|");

    format!("Supported image files ({formats})")
}
