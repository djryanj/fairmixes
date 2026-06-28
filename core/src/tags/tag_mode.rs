// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

/// Set the general mode for handling tags:
/// Copy - copy all tags 1:1 from the source files, without modification
/// Retag - strip all tags, write new tags based on per-tag settings
/// Untag - output files without any tags
#[derive(Clone, Debug)]
pub enum TagMode {
    Copy,
    Retag,
    Untag
}

impl TagMode {
    pub const ALL_KEYS: [&'static str; 3] = [
        "copy",
        "retag",
        "untag"
    ];
}

impl Default for TagMode {
    fn default() -> TagMode {
        TagMode::Retag
    }
}

impl TryFrom<&str> for TagMode {
    type Error = ();

    fn try_from(key: &str) -> Result<TagMode, ()> {
        match key {
            "copy" => Ok(TagMode::Copy),
            "retag" => Ok(TagMode::Retag),
            "untag" => Ok(TagMode::Untag),
            _ => Err(())
        }
    }
}

impl Into<&str> for &TagMode {
    fn into(self) -> &'static str {
        match self {
            TagMode::Copy => "copy",
            TagMode::Retag => "retag",
            TagMode::Untag => "untag"
        }
    }
}
