// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

// According to https://evilmartians.com/chronicles/oklch-in-css-why-quit-rgb-hsl the
// chroma component in oklch does never exceed 0.37 in P3 or sRGB.

use std::hash::Hash;
use std::ops::Range;

use indoc::formatdoc;
use serde::{Deserialize, Serialize};

use crate::{
    CoverGenerator,
    ImageView,
    Origin,
    Propagating,
    PropagatingIn,
    PropagatingInOut,
    PropagatingOut,
    PropagatingThrough
};

mod dark;
mod light;

use dark::DARK;
use light::LIGHT;

pub enum ThemeBase {
    Dark,
    Light
}

#[derive(Clone, Copy, Debug, Deserialize, Hash, Serialize)]
pub enum ThemeFont {
    Default,
    SystemMono,
    SystemSans
}

#[derive(Clone, Copy, Debug, Deserialize, Hash, Serialize)]
pub enum ThemeMode {
    Adaptive,
    Dark,
    Light
}

#[derive(Clone, Debug)]
pub struct ThemePaint {
    pub accent_brightening: Option<u8>,
    pub accent_chroma: Option<u8>,
    pub accent_hue: Option<u16>,
    pub background_alpha: Option<u8>,
    pub background_image: Option<ImageView>,
    pub base_chroma: Option<u8>,
    pub base_hue: Option<u16>,
    pub dynamic_range: Option<u8>,
}

#[derive(Clone, Debug)]
pub struct ThemePropagating {
    pub cover_generator: Propagating<CoverGenerator>,
    pub dark: Propagating<ThemePaint>,
    pub font: Propagating<ThemeFont>,
    pub mode: Propagating<ThemeMode>,
    pub light: Propagating<ThemePaint>,
    pub round_corners: Propagating<bool>,
    pub waveforms: Propagating<Waveforms>
}

#[derive(Clone, Debug)]
pub struct ThemePropagatingIn {
    pub cover_generator: PropagatingIn<CoverGenerator>,
    pub dark: PropagatingIn<ThemePaint>,
    pub font: PropagatingIn<ThemeFont>,
    pub mode: PropagatingIn<ThemeMode>,
    pub light: PropagatingIn<ThemePaint>,
    pub round_corners: PropagatingIn<bool>,
    pub waveforms: PropagatingIn<Waveforms>
}

#[derive(Clone, Debug)]
pub struct ThemePropagatingInOut {
    pub cover_generator: PropagatingInOut<CoverGenerator>,
    pub dark: PropagatingInOut<ThemePaint>,
    pub font: PropagatingInOut<ThemeFont>,
    pub mode: PropagatingInOut<ThemeMode>,
    pub light: PropagatingInOut<ThemePaint>,
    pub round_corners: PropagatingInOut<bool>,
    pub waveforms: PropagatingInOut<Waveforms>
}

#[derive(Clone, Debug)]
pub struct ThemePropagatingOut {
    pub cover_generator: PropagatingOut<CoverGenerator>,
    pub dark: PropagatingOut<ThemePaint>,
    pub font: PropagatingOut<ThemeFont>,
    pub mode: PropagatingOut<ThemeMode>,
    pub light: PropagatingOut<ThemePaint>,
    pub round_corners: PropagatingOut<bool>,
    pub waveforms: PropagatingOut<Waveforms>
}

#[derive(Clone, Debug)]
pub struct ThemePropagatingThrough {
    pub cover_generator: PropagatingThrough<CoverGenerator>,
    pub dark: PropagatingThrough<ThemePaint>,
    pub font: PropagatingThrough<ThemeFont>,
    pub mode: PropagatingThrough<ThemeMode>,
    pub light: PropagatingThrough<ThemePaint>,
    pub round_corners: PropagatingThrough<bool>,
    pub waveforms: PropagatingThrough<Waveforms>
}

#[derive(Clone, Debug)]
pub struct ThemeResolved<'a> {
    pub cover_generator: &'a CoverGenerator,
    pub dark: &'a ThemePaint,
    pub font: &'a ThemeFont,
    pub mode: &'a ThemeMode,
    pub light: &'a ThemePaint,
    pub round_corners: &'a bool,
    pub waveforms: &'a Waveforms
}

/// A set of static hsl fallback values for the theme, provided for when oklch
/// is not supported in the visitor's browser.
pub struct ThemeVarsHsl;

pub struct ThemeVarsOklch {
    pub background_1_lightness_range: Range<f32>,
    pub background_2_lightness_range: Range<f32>,
    pub background_3_lightness_range: Range<f32>,
    pub background_accent_lightness_range: Range<f32>,
    pub background_middleground_lightness_range: Range<f32>,
    pub foreground_1_focus_variable: &'static str,
    pub foreground_1_lightness: f32,
    pub foreground_2_lightness: f32,
    pub foreground_3_focus_variable: &'static str,
    pub foreground_3_lightness: f32,
    pub foreground_accent_lightness: f32,
    pub foreground_middleground_lightness: f32,
    pub middleground_accent_lightness_range: Range<f32>,
    pub middleground_lightness: f32,
    pub veil_alpha_range: Range<f32>
}

#[derive(Clone, Copy, Debug, Deserialize, Hash, Serialize)]
pub enum Waveforms {
    Absolute,
    Disabled,
    Relative
}

impl ThemeBase {
    pub fn from_key(key: &str) -> Option<ThemeBase> {
        match key {
            "dark" => Some(ThemeBase::Dark),
            "light" => Some(ThemeBase::Light),
            _ => None
        }
    }

    pub fn to_key(&self) -> &'static str {
        match self {
            ThemeBase::Dark => "dark",
            ThemeBase::Light => "light"
        }
    }

    pub fn vars(&self) -> ThemeVarsOklch {
        match self {
            ThemeBase::Dark => DARK,
            ThemeBase::Light => LIGHT
        }
    }
}

impl ThemeMode {
    pub fn from_key(key: &str) -> Option<ThemeMode> {
        match key {
            "adaptive" => Some(ThemeMode::Adaptive),
            "dark" => Some(ThemeMode::Dark),
            "light" => Some(ThemeMode::Light),
            _ => None
        }
    }

    pub fn to_key(&self) -> &'static str {
        match self {
            ThemeMode::Adaptive => "adaptive",
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light"
        }
    }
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

impl From<&ThemePropagatingThrough> for ThemePropagating {
    fn from(item: &ThemePropagatingThrough) -> ThemePropagating {
        ThemePropagating {
            cover_generator: Propagating::from(&item.cover_generator),
            dark: Propagating::from(&item.dark),
            font: Propagating::from(&item.font),
            mode: Propagating::from(&item.mode),
            light: Propagating::from(&item.light),
            round_corners: Propagating::from(&item.round_corners),
            waveforms: Propagating::from(&item.waveforms)
        }
    }
}

impl Into<ThemePropagatingIn> for ThemePropagating {
    fn into(self) -> ThemePropagatingIn {
        ThemePropagatingIn {
            cover_generator: self.cover_generator.into(),
            dark: self.dark.into(),
            font: self.font.into(),
            mode: self.mode.into(),
            light: self.light.into(),
            round_corners: self.round_corners.into(),
            waveforms: self.waveforms.into()
        }
    }
}

impl Into<ThemePropagatingInOut> for ThemePropagating {
    fn into(self) -> ThemePropagatingInOut {
        ThemePropagatingInOut {
            cover_generator: self.cover_generator.into(),
            dark: self.dark.into(),
            font: self.font.into(),
            mode: self.mode.into(),
            light: self.light.into(),
            round_corners: self.round_corners.into(),
            waveforms: self.waveforms.into()
        }
    }
}

impl Into<ThemePropagatingThrough> for ThemePropagating {
    fn into(self) -> ThemePropagatingThrough {
        ThemePropagatingThrough {
            cover_generator: self.cover_generator.into(),
            dark: self.dark.into(),
            font: self.font.into(),
            mode: self.mode.into(),
            light: self.light.into(),
            round_corners: self.round_corners.into(),
            waveforms: self.waveforms.into()
        }
    }
}

impl ThemePropagatingIn {
    pub fn resolved(&self) -> ThemeResolved<'_> {
        ThemeResolved {
            cover_generator: self.cover_generator.resolved(),
            dark: self.dark.resolved(),
            font: self.font.resolved(),
            light: self.light.resolved(),
            mode: self.mode.resolved(),
            round_corners: self.round_corners.resolved(),
            waveforms: self.waveforms.resolved()
        }
    }
}

impl ThemePropagatingInOut {
    pub fn propagate(&self, origin: &Origin) -> ThemePropagating {
        ThemePropagating {
            cover_generator: self.cover_generator.propagate(origin),
            dark: self.dark.propagate(origin),
            font: self.font.propagate(origin),
            mode: self.mode.propagate(origin),
            light: self.light.propagate(origin),
            round_corners: self.round_corners.propagate(origin),
            waveforms: self.waveforms.propagate(origin)
        }
    }

    pub fn resolved(&self) -> ThemeResolved<'_> {
        ThemeResolved {
            cover_generator: self.cover_generator.resolved(),
            dark: self.dark.resolved(),
            font: self.font.resolved(),
            light: self.light.resolved(),
            mode: self.mode.resolved(),
            round_corners: self.round_corners.resolved(),
            waveforms: self.waveforms.resolved()
        }
    }
}

impl ThemePropagatingOut {
    pub fn new() -> ThemePropagatingOut {
        ThemePropagatingOut {
            cover_generator: PropagatingOut::new(CoverGenerator::LooneyTunes),
            dark: PropagatingOut::new(ThemePaint::new()),
            font: PropagatingOut::new(ThemeFont::Default),
            light: PropagatingOut::new(ThemePaint::new()),
            mode: PropagatingOut::new(ThemeMode::Adaptive),
            round_corners: PropagatingOut::new(false),
            waveforms: PropagatingOut::new(Waveforms::Relative)
        }
    }

    pub fn propagate(&self) -> ThemePropagating {
        ThemePropagating {
            cover_generator: self.cover_generator.propagate(),
            dark: self.dark.propagate(),
            font: self.font.propagate(),
            light: self.light.propagate(),
            mode: self.mode.propagate(),
            round_corners: self.round_corners.propagate(),
            waveforms: self.waveforms.propagate()
        }
    }

    pub fn resolved(&self) -> ThemeResolved<'_> {
        ThemeResolved {
            cover_generator: self.cover_generator.resolved(),
            dark: self.dark.resolved(),
            font: self.font.resolved(),
            light: self.light.resolved(),
            mode: self.mode.resolved(),
            round_corners: self.round_corners.resolved(),
            waveforms: self.waveforms.resolved()
        }
    }
}

impl ThemePropagatingThrough {
    pub fn propagate(&self, origin: &Origin) -> ThemePropagating {
        ThemePropagating {
            cover_generator: self.cover_generator.propagate(origin),
            dark: self.dark.propagate(origin),
            font: self.font.propagate(origin),
            mode: self.mode.propagate(origin),
            light: self.light.propagate(origin),
            round_corners: self.round_corners.propagate(origin),
            waveforms: self.waveforms.propagate(origin)
        }
    }
}

impl ThemeVarsHsl {
    pub const BACKGROUND_1_LIGHTNESS: f32 = 90.0;
    pub const BACKGROUND_2_LIGHTNESS: f32 = 76.83;
    pub const BACKGROUND_3_LIGHTNESS: f32 = 62.06;
    pub const BACKGROUND_ACCENT_LIGHTNESS: f32 = 31.69;
    pub const BACKGROUND_MIDDLEGROUND_LIGHTNESS: f32 = 52.0;
    pub const FOREGROUND_1_LIGHTNESS: f32 = 0.0;
    pub const FOREGROUND_1_FOCUS: &'static str = "--fg-3";
    pub const FOREGROUND_2_LIGHTNESS: f32 = 8.6;
    pub const FOREGROUND_3_LIGHTNESS: f32 = 28.06;
    pub const FOREGROUND_3_FOCUS: &'static str = "--bg-mg";
    pub const FOREGROUND_ACCENT_LIGHTNESS: f32 = 100.0;
    pub const FOREGROUND_MIDDLEGROUND_LIGHTNESS: f32 = 28.0;
    pub const MIDDLEGROUND_LIGHTNESS: f32 = 38.86;
}

impl ThemeVarsOklch {
    pub fn chroma_attenuator(lightness: f32) -> f32 {
        // This can be tuned to modify the attenuation ramp, where a
        // minimum value (> 0%) means the attenuation only happens
        // right before black/white, and the maximum value of 50% means the
        // attenuation happens gradually througout the entire gray range,
        // only being inactive at exactly 50% lightness.
        let ramp = 50.0;

        // Shaps the ramp with a sine function (slope as it occurs between 0-90 degrees)
        let shape = |attenuator: f32| (attenuator * std::f32::consts::FRAC_PI_2).sin();

        if lightness < ramp {
            let attenuator = lightness / ramp; // 0.0 (full attenuation) - 1.0 (no attenuation)
            shape(attenuator)
        } else if lightness > 100.0 - ramp {
            let attenuator = (100.0 - lightness) / ramp; // 1.0 (no attenuation) - 0.0 (full attenuation)
            shape(attenuator)
        } else {
            // Lightness lies within the unattenuated mid-range, no attenuation
            1.0
        }
    }

    pub fn print_js(&self, constant_name: &str) -> String {
        let background_1_lightness_end = &self.background_1_lightness_range.end;
        let background_1_lightness_start = &self.background_1_lightness_range.start;
        let background_2_lightness_end = &self.background_2_lightness_range.end;
        let background_2_lightness_start = &self.background_2_lightness_range.start;
        let background_3_lightness_end = &self.background_3_lightness_range.end;
        let background_3_lightness_start = &self.background_3_lightness_range.start;
        let background_accent_lightness_end = &self.background_accent_lightness_range.end;
        let background_accent_lightness_start = &self.background_accent_lightness_range.start;
        let background_middleground_lightness_end = &self.background_middleground_lightness_range.end;
        let background_middleground_lightness_start = &self.background_middleground_lightness_range.start;
        let foreground_1_focus_variable = &self.foreground_1_focus_variable;
        let foreground_1_lightness = &self.foreground_1_lightness;
        let foreground_2_lightness = &self.foreground_2_lightness;
        let foreground_3_focus_variable = &self.foreground_3_focus_variable;
        let foreground_3_lightness = &self.foreground_3_lightness;
        let foreground_accent_lightness = &self.foreground_accent_lightness;
        let foreground_middleground_lightness = &self.foreground_middleground_lightness;
        let middleground_accent_lightness_end = &self.middleground_accent_lightness_range.end;
        let middleground_accent_lightness_start = &self.middleground_accent_lightness_range.start;
        let middleground_lightness = &self.middleground_lightness;
        let veil_alpha_range_end = &self.veil_alpha_range.end;
        let veil_alpha_range_start = &self.veil_alpha_range.start;

        formatdoc!(r#"
            const {constant_name} = {{
                background1LightnessRange: [{background_1_lightness_start}, {background_1_lightness_end}],
                background2LightnessRange: [{background_2_lightness_start}, {background_2_lightness_end}],
                background3LightnessRange: [{background_3_lightness_start}, {background_3_lightness_end}],
                backgroundAccentLightnessRange: [{background_accent_lightness_start}, {background_accent_lightness_end}],
                backgroundMiddlegroundLightnessRange: [{background_middleground_lightness_start}, {background_middleground_lightness_end}],
                foreground1FocusVariable: '{foreground_1_focus_variable}',
                foreground1Lightness: {foreground_1_lightness},
                foreground2Lightness: {foreground_2_lightness},
                foreground3FocusVariable: '{foreground_3_focus_variable}',
                foreground3Lightness: {foreground_3_lightness},
                foregroundAccentLightness: {foreground_accent_lightness},
                foregroundMiddlegroundLightness: {foreground_middleground_lightness},
                middlegroundAccentLightnessRange: [{middleground_accent_lightness_start}, {middleground_accent_lightness_end}],
                middlegroundLightness: {middleground_lightness},
                veilAlphaRange: [{veil_alpha_range_start}, {veil_alpha_range_end}]
            }};
        "#)
    }
}

impl Waveforms {
    pub fn disabled(&self) -> bool {
        match self {
            Waveforms::Absolute => false,
            Waveforms::Disabled => true,
            Waveforms::Relative => false
        }
    }

    pub fn enabled(&self) -> bool {
        match self {
            Waveforms::Absolute => true,
            Waveforms::Disabled => false,
            Waveforms::Relative => true
        }
    }

    pub fn from_key(key: &str) -> Option<Waveforms> {
        match key {
            "absolute" => Some(Waveforms::Absolute),
            "disabled" => Some(Waveforms::Disabled),
            "relative" => Some(Waveforms::Relative),
            _ => None
        }
    }

    pub fn relative(&self) -> bool {
        match self {
            Waveforms::Absolute => false,
            Waveforms::Disabled => false,
            Waveforms::Relative => true
        }
    }

    pub fn to_key(&self) -> &'static str {
        match self {
            Waveforms::Absolute => "absolute",
            Waveforms::Disabled => "disabled",
            Waveforms::Relative => "relative"
        }
    }
}
