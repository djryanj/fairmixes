// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

/// Retagging behavior for a single tag.
///
/// Auto – write or omit this tag based on available data and context
/// Copy – copy this tag 1:1 from the source file, without modification
/// Omit – never write this tag
#[derive(Clone, Debug)]
pub enum Retag {
    Auto,
    Copy,
    Omit
}

impl Retag {
    pub const ALL_KEYS: [&'static str; 3] = [
        "auto",
        "copy",
        "omit"
    ];
}

impl TryFrom<&str> for Retag {
    type Error = ();

    fn try_from(value: &str) -> Result<Retag, ()> {
        match value {
            "auto" => Ok(Retag::Auto),
            "copy" => Ok(Retag::Copy),
            "omit" => Ok(Retag::Omit),
            _ => Err(())
        }
    }
}

impl Into<&str> for &Retag {
    fn into(self) -> &'static str {
        match self {
            Retag::Auto => "auto",
            Retag::Copy => "copy",
            Retag::Omit => "omit"
        }
    }
}
