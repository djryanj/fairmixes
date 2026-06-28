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

        let b_overlay = match paint.background_image.is_some() {
            true => {
                let background_overlay_alpha = 100 - paint.background_alpha;
                format!("--b-overlay: hsl(0 0% {background_1_lightness}% / {background_overlay_alpha}%);")
            }
            false => String::new()
        };

        formatdoc!(r#"
            {b_overlay}
            --b-acc: hsl(0 0% {background_accent_lightness}%);
            --b-acc-80: hsl(0 0% {background_accent_lightness}% / 80%);
            --b-m: hsl(0 0% {background_middleground_lightness}%);
            --b1: hsl(0 0% {background_1_lightness}%);
            --b1-90: hsl(0 0% {background_1_lightness}% / 90%);
            --b1-80: hsl(0 0% {background_1_lightness}% / 80%);
            --b2: hsl(0 0% {background_2_lightness}%);
            --b2-80: hsl(0 0% {background_2_lightness}% / 80%);
            --b3: hsl(0 0% {background_3_lightness}%);
            --f-acc: hsl(0 0% {foreground_accent_lightness}%);
            --f-m: hsl(0 0% {foreground_middleground_lightness}%);
            --f1: hsl(0 0% {foreground_1_lightness}%);
            --f1-focus: var({foreground_1_focus_variable});
            --f1-veil: hsl(0 0% {foreground_1_lightness}% / var(--veil-a));
            --f2: hsl(0 0% {foreground_2_lightness}%);
            --f3: hsl(0 0% {foreground_3_lightness}%);
            --f3-focus: var({foreground_3_focus_variable});
            --m: hsl(0 0% {middleground_lightness}%);
            --m-acc: hsl(0 0% {middleground_accent_lightness}%);
            --m-acc-80: hsl(0 0% {middleground_accent_lightness}% / 80%);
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

        let b_overlay = if paint.background_image.is_some() {
            let b_overlay_a = OkaPercent(100.0 - paint.background_alpha as f32);
            let b_overlay = theme_oklch.b1.alpha(b_overlay_a).css();
            format!("--{prefix}b-overlay: {b_overlay};")
        } else {
            String::new()
        };

        let b_acc = theme_oklch.b_acc.css();
        let b_acc_80 = theme_oklch.b_acc.alpha(OkaPercent(80.0)).css();
        let b_m = theme_oklch.b_m.css();
        let b1 = theme_oklch.b1.css();
        let b1_80 = theme_oklch.b1.alpha(OkaPercent(80.0)).css();
        let b1_90 = theme_oklch.b1.alpha(OkaPercent(90.0)).css();
        let b2 = theme_oklch.b2.css();
        let b2_80 = theme_oklch.b2.alpha(OkaPercent(80.0)).css();
        let b3 = theme_oklch.b3.css();
        let f_acc = theme_oklch.f_acc.chroma(OkcPercent(0.0)).hue(OkhDegrees(0.0)).css();
        let f_m = theme_oklch.f_m.css();
        let f1 = theme_oklch.f1.css();
        let f1_focus = format!("var({})", theme_oklch.f1_focus_var);
        let f1_veil = theme_oklch.f1_veil.css();
        let f2 = theme_oklch.f2.css();
        let f3 = theme_oklch.f3.css();
        let f3_focus = format!("var({})", theme_oklch.f3_focus_var);
        let m = theme_oklch.m.css();
        let m_acc = theme_oklch.m_acc.css();
        let m_acc_80 = theme_oklch.m_acc.alpha(OkaPercent(80.0)).css();

        formatdoc!(r#"
            {b_overlay}
            --{prefix}b-acc: {b_acc};
            --{prefix}b-acc-80: {b_acc_80};
            --{prefix}b-m: {b_m};
            --{prefix}b1: {b1};
            --{prefix}b1-90: {b1_90};
            --{prefix}b1-80: {b1_80};
            --{prefix}b2: {b2};
            --{prefix}b2-80: {b2_80};
            --{prefix}b3: {b3};
            --{prefix}f-acc: {f_acc};
            --{prefix}f-m: {f_m};
            --{prefix}f1: {f1};
            --{prefix}f1-focus: {f1_focus};
            --{prefix}f1-veil: {f1_veil};
            --{prefix}f2: {f2};
            --{prefix}f3: {f3};
            --{prefix}f3-focus: {f3_focus};
            --{prefix}m: {m};
            --{prefix}m-acc: {m_acc};
            --{prefix}m-acc-80: {m_acc_80};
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
