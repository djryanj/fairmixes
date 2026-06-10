// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use indoc::formatdoc;
use serde::{Deserialize, Serialize};

use faircamp_util::url_safe_hash_base64;

use crate::{
    OkaPercent,
    OkcPercent,
    OkhDegrees,
    ThemeBase,
    ThemeFont,
    ThemePaint,
    ThemeVarsHsl,
    Waveforms
};

// TODO: We might want to add image dimension metadata for renderers that want
// to use it?
#[derive(Clone, Debug, Deserialize, Hash, Serialize)]
pub struct ProcBackgroundAsset {
    pub content_hash: String,
    pub path: PathBuf,
    pub size: u64,
}

#[derive(Clone, Debug, Deserialize, Hash, Serialize)]
pub struct ProcTheme {
    pub dark: Option<ProcThemePaint>,
    pub font: ThemeFont,
    pub light: Option<ProcThemePaint>,
    pub round_corners: bool,
    pub waveforms: Waveforms
}

#[derive(Clone, Debug, Deserialize, Hash, Serialize)]
pub struct ProcThemePaint {
    pub accent_brightening: u8,
    pub accent_chroma: Option<u8>,
    pub accent_hue: Option<u16>,
    pub background_alpha: u8,
    pub background_image: Option<ProcBackgroundAsset>,
    pub base_chroma: u8,
    pub base_hue: u16,
    pub dynamic_range: u8
}

impl Default for ProcTheme {
    fn default() -> ProcTheme {
        let proc_paint = ProcThemePaint::default();

        ProcTheme {
            dark: Some(proc_paint.clone()),
            font: ThemeFont::default(),
            light: Some(proc_paint),
            round_corners: false,
            waveforms: Waveforms::default()
        }
    }
}

impl ProcTheme {
    // TODO: Clean up/follow up. Maybe implement a fallback dark_vars_hsl scheme?
    pub fn print_light_vars_hsl(paint: &ProcThemePaint) -> String {
        let background_1_lightness = ThemeVarsHsl::BACKGROUND_1_LIGHTNESS;
        let background_2_lightness = ThemeVarsHsl::BACKGROUND_2_LIGHTNESS;
        let background_3_lightness = ThemeVarsHsl::BACKGROUND_3_LIGHTNESS;
        let background_accent_lightness = ThemeVarsHsl::BACKGROUND_ACCENT_LIGHTNESS;
        let background_middleground_lightness = ThemeVarsHsl::BACKGROUND_MIDDLEGROUND_LIGHTNESS;
        let foreground_1_focus_variable = ThemeVarsHsl::FOREGROUND_1_FOCUS;
        let foreground_1_lightness = ThemeVarsHsl::FOREGROUND_1_LIGHTNESS;
        let foreground_2_lightness = ThemeVarsHsl::FOREGROUND_2_LIGHTNESS;
        let foreground_3_focus_variable = ThemeVarsHsl::FOREGROUND_3_FOCUS;
        let foreground_3_lightness = ThemeVarsHsl::FOREGROUND_3_LIGHTNESS;
        let foreground_accent_lightness = ThemeVarsHsl::FOREGROUND_ACCENT_LIGHTNESS;
        let foreground_middleground_lightness = ThemeVarsHsl::FOREGROUND_MIDDLEGROUND_LIGHTNESS;
        let middleground_lightness = ThemeVarsHsl::MIDDLEGROUND_LIGHTNESS;
        let middleground_accent_lightness = ThemeVarsHsl::BACKGROUND_ACCENT_LIGHTNESS;

        let bg_overlay = match paint.background_image.is_some() {
            true => {
                let background_overlay_alpha = 100 - paint.background_alpha;
                format!("--bg-overlay: hsl(0 0% {background_1_lightness}% / {background_overlay_alpha}%);")
            }
            false => String::new()
        };

        formatdoc!(r#"
            {bg_overlay}
            --bg-1: hsl(0 0% {background_1_lightness}%);
            --bg-1-90: hsl(0 0% {background_1_lightness}% / 90%);
            --bg-1-80: hsl(0 0% {background_1_lightness}% / 80%);
            --bg-2: hsl(0 0% {background_2_lightness}%);
            --bg-2-80: hsl(0 0% {background_2_lightness}% / 80%);
            --bg-3: hsl(0 0% {background_3_lightness}%);
            --bg-acc: hsl(0 0% {background_accent_lightness}%);
            --bg-acc-80: hsl(0 0% {background_accent_lightness}% / 80%);
            --bg-mg: hsl(0 0% {background_middleground_lightness}%);
            --fg-1: hsl(0 0% {foreground_1_lightness}%);
            --fg-1-focus: var({foreground_1_focus_variable});
            --fg-1-veil: hsl(0 0% {foreground_1_lightness}% / var(--veil-a));
            --fg-2: hsl(0 0% {foreground_2_lightness}%);
            --fg-3: hsl(0 0% {foreground_3_lightness}%);
            --fg-3-focus: var({foreground_3_focus_variable});
            --fg-acc: hsl(0 0% {foreground_accent_lightness}%);
            --fg-mg: hsl(0 0% {foreground_middleground_lightness}%);
            --mg: hsl(0 0% {middleground_lightness}%);
            --mg-acc: hsl(0 0% {middleground_accent_lightness}%);
            --mg-acc-80: hsl(0 0% {middleground_accent_lightness}% / 80%);
        "#)
    }

    pub fn print_vars_oklch(
        base: ThemeBase,
        paint: &ProcThemePaint,
        prefix: &str
    ) -> String {
        let accent_brightening = paint.accent_brightening;
        let accent_chroma = paint.accent_chroma;
        let accent_hue = paint.accent_hue;
        let base_chroma = paint.base_chroma;
        let base_hue = paint.base_hue;
        let dynamic_range = paint.dynamic_range;

        let theme_oklch = base.params().compute(
            accent_brightening,
            accent_chroma,
            accent_hue,
            base_chroma,
            base_hue,
            dynamic_range
        );

        let bg_overlay = if paint.background_image.is_some() {
            let bg_overlay_a = OkaPercent(100.0 - paint.background_alpha as f32);
            let bg_overlay = theme_oklch.bg_1.alpha(bg_overlay_a).css();
            format!("--{prefix}bg-overlay: {bg_overlay}")
        } else {
            String::new()
        };

        let bg_1 = theme_oklch.bg_1.css();
        let bg_1_80 = theme_oklch.bg_1.alpha(OkaPercent(80.0)).css();
        let bg_1_90 = theme_oklch.bg_1.alpha(OkaPercent(90.0)).css();
        let bg_2 = theme_oklch.bg_2.css();
        let bg_2_80 = theme_oklch.bg_2.alpha(OkaPercent(80.0)).css();
        let bg_3 = theme_oklch.bg_3.css();
        let bg_acc = theme_oklch.bg_acc.css();
        let bg_acc_80 = theme_oklch.bg_acc.alpha(OkaPercent(80.0)).css();
        let bg_mg = theme_oklch.bg_mg.css();
        let fg_1 = theme_oklch.fg_1.css();
        let fg_1_focus = format!("var({})", theme_oklch.fg_1_focus_var);
        let fg_1_veil = theme_oklch.fg_1_veil.css();
        let fg_2 = theme_oklch.fg_2.css();
        let fg_3 = theme_oklch.fg_3.css();
        let fg_3_focus = format!("var({})", theme_oklch.fg_3_focus_var);
        let fg_acc = theme_oklch.fg_acc.chroma(OkcPercent(0.0)).hue(OkhDegrees(0.0)).css();
        let fg_mg = theme_oklch.fg_mg.css();
        let mg = theme_oklch.mg.css();
        let mg_acc = theme_oklch.mg_acc.css();
        let mg_acc_80 = theme_oklch.mg_acc.alpha(OkaPercent(80.0)).css();

        formatdoc!(r#"
            {bg_overlay}
            --{prefix}bg-1: {bg_1};
            --{prefix}bg-1-90: {bg_1_90};
            --{prefix}bg-1-80: {bg_1_80};
            --{prefix}bg-2: {bg_2};
            --{prefix}bg-2-80: {bg_2_80};
            --{prefix}bg-3: {bg_3};
            --{prefix}bg-acc: {bg_acc};
            --{prefix}bg-acc-80: {bg_acc_80};
            --{prefix}bg-mg: {bg_mg};
            --{prefix}fg-1: {fg_1};
            --{prefix}fg-1-focus: {fg_1_focus};
            --{prefix}fg-1-veil: {fg_1_veil};
            --{prefix}fg-2: {fg_2};
            --{prefix}fg-3: {fg_3};
            --{prefix}fg-3-focus: {fg_3_focus};
            --{prefix}fg-acc: {fg_acc};
            --{prefix}fg-mg: {fg_mg};
            --{prefix}mg: {mg};
            --{prefix}mg-acc: {mg_acc};
            --{prefix}mg-acc-80: {mg_acc_80};
        "#)
    }

    pub fn stylesheet_filename(&self) -> String {
        format!("theme-{}.css", url_safe_hash_base64(self))
    }
}

impl Default for ProcThemePaint {
    fn default() -> ProcThemePaint {
        let paint = ThemePaint::new();

        ProcThemePaint {
            accent_brightening: paint.accent_brightening(),
            accent_chroma: paint.accent_chroma(),
            accent_hue: paint.accent_hue(),
            background_alpha: paint.background_alpha(),
            background_image: None,
            base_chroma: paint.base_chroma(),
            base_hue: paint.base_hue(),
            dynamic_range: paint.dynamic_range()
        }
    }
}
