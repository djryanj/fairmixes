// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::Retag;

/// Set behavior for all tags:
/// Copy – copy all tags 1:1 from the source files, without modification
/// Retag – strip all tags, write new tags based on per-tag settings
/// Untag – output files without any tags
#[derive(Clone, Debug)]
pub enum TagAgenda {
    Copy,
    Retag {
        album: Retag,
        album_artist: Retag,
        artist: Retag,
        image: Retag,
        title: Retag,
        track: Retag
    },
    Untag
}
