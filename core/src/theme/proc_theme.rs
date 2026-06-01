// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ops::Range;
use std::path::PathBuf;

use indoc::formatdoc;
use serde::{Deserialize, Serialize};

use faircamp_util::url_safe_hash_base64;

use crate::{
    ThemeBase,
    ThemeFont,
    ThemePaint,
    ThemeVarsHsl,
    ThemeVarsOklch,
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
    pub accent_chroma: u8,
    pub accent_hue: u16,
    pub background_alpha: u8,
    pub background_image: Option<ProcBackgroundAsset>,
    pub base_chroma: u8,
    pub base_hue: u16,
    pub dynamic_range: u8
}

impl Default for ProcTheme {
    fn default() -> ProcTheme {
        let paint = ThemePaint::new();

        let proc_paint = ProcThemePaint {
            accent_brightening: paint.accent_brightening(),
            accent_chroma: paint.accent_chroma(),
            accent_hue: paint.accent_hue(),
            background_alpha: paint.background_alpha(),
            background_image: None,
            base_chroma: paint.base_chroma(),
            base_hue: paint.base_hue(),
            dynamic_range: paint.dynamic_range()
        };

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
            --bg-1-overlay: hsl(0 0% {background_1_lightness}% / 80%);
            --bg-2: hsl(0 0% {background_2_lightness}%);
            --bg-2-overlay: hsl(0 0% {background_2_lightness}% / 80%);
            --bg-3: hsl(0 0% {background_3_lightness}%);
            --bg-acc: hsl(0 0% {background_accent_lightness}%);
            --bg-acc-overlay: hsl(0 0% {background_accent_lightness}% / 80%);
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
            --mg-acc-overlay: hsl(0 0% {middleground_accent_lightness}% / 80%);
        "#)
    }

    pub fn print_vars_oklch(
        base: ThemeBase,
        paint: &ProcThemePaint,
        prefix: &str
    ) -> String {
        let oklch = |l: f32, c: f32, h: u16| format!("oklch({l}% {c}% {h})");
        let oklcha = |l: f32, c: f32, h: u16, a: f32| format!("oklch({l}% {c}% {h} / {a}%)");

        fn pick_from_range(factor: u8, variable: &Range<f32>) -> f32 {
            variable.start + (factor as f32 / 100.0) * (variable.end - variable.start)
        }

        let background_1_lightness = pick_from_range(paint.dynamic_range, &base.vars().background_1_lightness_range);
        let background_2_lightness = pick_from_range(paint.dynamic_range, &base.vars().background_2_lightness_range);
        let background_3_lightness = pick_from_range(paint.dynamic_range, &base.vars().background_3_lightness_range);
        let background_accent_lightness = pick_from_range(paint.accent_brightening, &base.vars().background_accent_lightness_range);
        let background_middleground_lightness = pick_from_range(paint.dynamic_range, &base.vars().background_middleground_lightness_range);
        let foreground_1_lightness = base.vars().foreground_1_lightness;
        let foreground_2_lightness = base.vars().foreground_2_lightness;
        let foreground_3_lightness = base.vars().foreground_3_lightness;
        let foreground_accent_lightness = base.vars().foreground_accent_lightness;
        let foreground_middleground_lightness = base.vars().foreground_middleground_lightness;
        let middleground_accent_lightness = pick_from_range(paint.accent_brightening, &base.vars().middleground_accent_lightness_range);
        let middleground_lightness = base.vars().middleground_lightness;
        let veil_alpha = pick_from_range(paint.dynamic_range, &base.vars().veil_alpha_range);

        let bg_overlay = match paint.background_image.is_some() {
            true => {
                let background_overlay_alpha = 100 - paint.background_alpha;
                let bg_overlay = oklcha(
                    background_1_lightness,
                    paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_1_lightness),
                    paint.base_hue,
                    background_overlay_alpha as f32
                );
                format!("--{prefix}bg-overlay: {bg_overlay};")
            }
            false => String::new()
        };

        let bg_1 = oklch(
            background_1_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_1_lightness),
            paint.base_hue
        );

        let bg_1_90 = oklcha(
            background_1_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_1_lightness),
            paint.base_hue,
            90.0
        );

        let bg_1_overlay = oklcha(
            background_1_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_1_lightness),
            paint.base_hue,
            80.0
        );

        let bg_2 = oklch(
            background_2_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_2_lightness),
            paint.base_hue
        );

        let bg_2_overlay = oklcha(
            background_2_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_2_lightness),
            paint.base_hue,
            80.0
        );

        let bg_3 = oklch(
            background_3_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_3_lightness),
            paint.base_hue
        );

        let bg_acc = oklch(
            background_accent_lightness,
            // TODO: accent_chroma used to bypass the chroma_attenuator attenuation (when
            //       it was not assigned from the fallback source of base_chroma) – check if the
            //       new behavior (which ALWAYS applies the attenuator) is problematic or somehow
            //       too different.
            paint.accent_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_accent_lightness),
            paint.accent_hue
        );

        let bg_acc_overlay = oklcha(
            background_accent_lightness,
            // TODO: accent_chroma used to bypass the chroma_attenuator attenuation (when
            //       it was not assigned from the fallback source of base_chroma) – check if the
            //       new behavior (which ALWAYS applies the attenuator) is problematic or somehow
            //       too different.
            paint.accent_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_accent_lightness),
            paint.accent_hue,
            80.0
        );

        let bg_mg = oklch(
            background_middleground_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_middleground_lightness),
            paint.base_hue
        );

        let fg_1 = oklch(
            foreground_1_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(foreground_1_lightness),
            paint.base_hue
        );

        let fg_1_focus = format!("var({})", base.vars().foreground_1_focus_variable);
        let fg_1_veil = oklcha(
            foreground_1_lightness,
            0.0,
            0,
            veil_alpha
        );

        let fg_2 = oklch(
            foreground_2_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(foreground_2_lightness),
            paint.base_hue
        );

        let fg_3 = oklch(
            foreground_3_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(foreground_3_lightness),
            paint.base_hue
        );

        let fg_3_focus = format!("var({})", base.vars().foreground_3_focus_variable);
        let fg_acc = oklch(
            foreground_accent_lightness,
            0.0,
            0
        );

        let fg_mg = oklch(
            foreground_middleground_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(foreground_middleground_lightness),
            paint.base_hue
        );

        let mg = oklch(
            middleground_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(middleground_lightness),
            paint.base_hue
        );

        let mg_acc = oklch(
            middleground_accent_lightness,
            // TODO: accent_chroma used to bypass the chroma_attenuator attenuation (when
            //       it was not assigned from the fallback source of base_chroma) – check if the
            //       new behavior (which ALWAYS applies the attenuator) is problematic or somehow
            //       too different.
            paint.accent_chroma as f32 * ThemeVarsOklch::chroma_attenuator(middleground_accent_lightness),
            paint.accent_hue
        );

        let mg_acc_overlay = oklcha(
            middleground_accent_lightness,
            // TODO: accent_chroma used to bypass the chroma_attenuator attenuation (when
            //       it was not assigned from the fallback source of base_chroma) – check if the
            //       new behavior (which ALWAYS applies the attenuator) is problematic or somehow
            //       too different.
            paint.accent_chroma as f32 * ThemeVarsOklch::chroma_attenuator(middleground_accent_lightness),
            paint.accent_hue,
            80.0
        );

        formatdoc!(r#"
            {bg_overlay}
            --{prefix}bg-1: {bg_1};
            --{prefix}bg-1-90: {bg_1_90};
            --{prefix}bg-1-overlay: {bg_1_overlay};
            --{prefix}bg-2: {bg_2};
            --{prefix}bg-2-overlay: {bg_2_overlay};
            --{prefix}bg-3: {bg_3};
            --{prefix}bg-acc: {bg_acc};
            --{prefix}bg-acc-overlay: {bg_acc_overlay};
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
            --{prefix}mg-acc-overlay: {mg_acc_overlay};
        "#)
    }

    pub fn stylesheet_filename(&self) -> String {
        format!("theme-{}.css", url_safe_hash_base64(self))
    }
}
