// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::ImageReference;

#[derive(Clone, Debug)]
pub struct ThemePaint {
    pub accent_brightening: Option<u8>,
    pub accent_chroma: Option<u8>,
    pub accent_hue: Option<u16>,
    pub background_alpha: Option<u8>,
    pub background_image: Option<ImageReference>,
    pub base_chroma: Option<u8>,
    pub base_hue: Option<u16>,
    pub dynamic_range: Option<u8>,
}

impl ThemePaint {
    pub fn accent_brightening(&self) -> u8 {
        self.accent_brightening.unwrap_or(50)
    }

    pub fn accent_chroma(&self) -> u8 {
        self.accent_chroma.unwrap_or(self.base_chroma())
    }

    pub fn accent_hue(&self) -> u16 {
        self.accent_hue.unwrap_or(self.base_hue())
    }

    pub fn background_alpha(&self) -> u8 {
        self.background_alpha.unwrap_or(10)
    }

    pub fn base_chroma(&self) -> u8 {
        self.base_chroma.unwrap_or(0)
    }

    pub fn base_hue(&self) -> u16 {
        self.base_hue.unwrap_or(0)
    }

    pub fn dynamic_range(&self) -> u8 {
        self.dynamic_range.unwrap_or(0)
    }

    pub fn new() -> ThemePaint {
        ThemePaint {
            accent_brightening: None,
            accent_chroma: None,
            accent_hue: None,
            background_alpha: None,
            background_image: None,
            base_chroma: None,
            base_hue: None,
            dynamic_range: None
        }
    }
}
