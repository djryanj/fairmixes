// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::CoverGenerator;

mod dark;
mod light;
mod proc_theme;
mod theme_base;
mod theme_defaults;
mod theme_font;
mod theme_mode;
mod theme_oklch;
mod theme_paint;
mod theme_settings;
mod theme_vars_hsl;
mod theme_params_oklch;
mod waveforms;

pub use proc_theme::{ProcBackgroundAsset, ProcTheme, ProcThemePaint};
pub use theme_base::ThemeBase;
pub use theme_defaults::{
    ThemeDefaultChains,
    ThemeDefaults
};
pub use theme_font::ThemeFont;
pub use theme_mode::ThemeMode;
pub use theme_oklch::{
    OkaPercent,
    OkcPercent,
    OkhDegrees,
    OklPercent,
    Oklch,
    ThemeOklch
};
pub use theme_paint::ThemePaint;
pub use theme_settings::ThemeSettings;
pub use theme_vars_hsl::ThemeVarsHsl;
pub use theme_params_oklch::ThemeParamsOklch;
pub use waveforms::Waveforms;

use dark::DARK;
use light::LIGHT;

#[derive(Clone, Debug)]
pub struct Theme {
    pub cover_generator: CoverGenerator,
    pub dark: ThemePaint,
    pub font: ThemeFont,
    pub mode: ThemeMode,
    pub light: ThemePaint,
    pub round_corners: bool,
    pub waveforms: Waveforms
}
