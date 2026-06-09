// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Hash, Serialize)]
pub enum ThemeFont {
    BundledDefault,
    SystemMono,
    SystemSans,
    SystemSerif
}

impl ThemeFont {
    pub const ALL_KEYS: [&'static str; 4] = [
        "bundled-default",
        "system-mono",
        "system-sans",
        "system-serif"
    ];

    pub fn key(&self) -> &'static str {
        match self {
            ThemeFont::BundledDefault => "bundled-default",
            ThemeFont::SystemMono => "system-mono",
            ThemeFont::SystemSans => "system-sans",
            ThemeFont::SystemSerif => "system-serif"
        }
    }
}

impl Default for ThemeFont {
    fn default() -> ThemeFont {
        ThemeFont::BundledDefault
    }
}

impl TryFrom<&str> for ThemeFont {
    type Error = ();

    fn try_from(key: &str) -> Result<ThemeFont, ()> {
        match key {
            "bundled-default" => Ok(ThemeFont::BundledDefault),
            "system-mono" => Ok(ThemeFont::SystemMono),
            "system-sans" => Ok(ThemeFont::SystemSans),
            "system-serif" => Ok(ThemeFont::SystemSerif),
            _ => Err(())
        }
    }
}
