// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

// According to https://evilmartians.com/chronicles/oklch-in-css-why-quit-rgb-hsl the
// chroma component in oklch does never exceed 0.37 in P3 or sRGB.

use std::ops::Range;

use indoc::formatdoc;

use crate::{
    OkaPercent,
    OkcPercent,
    OkhDegrees,
    OklPercent,
    Oklch,
    ThemeOklch
};

/// Glossary:
/// - bg = background
/// - fg = foreground
/// - mg = middleground
/// - a = alpha
/// - c = chroma
/// - l = lightness
/// - h = hue
/// - acc = accent
pub struct ThemeParamsOklch {
    pub bg_1_l_range: Range<f32>,
    pub bg_2_l_range: Range<f32>,
    pub bg_3_l_range: Range<f32>,
    pub bg_acc_l_range: Range<f32>,
    pub bg_mg_l_range: Range<f32>,
    pub fg_1_focus_var: &'static str,
    pub fg_1_l: f32,
    pub fg_2_l: f32,
    pub fg_3_focus_var: &'static str,
    pub fg_3_l: f32,
    pub fg_acc_l: f32,
    pub fg_mg_l: f32,
    pub mg_acc_l_range: Range<f32>,
    pub mg_l: f32,
    pub veil_a_range: Range<f32>
}

impl ThemeParamsOklch {
    /// Given the lightness (0-100) of a color we want to construct this
    /// returns a factor by which the chroma (colorfulness) of that color
    /// should be attenuated (toned down). This is needed because perfect
    /// black/white (lightness 0/100) can not contain any color, and in the
    /// OKLCH model really weird things happen when you try to construct a
    /// color that is supposed to be nearly or exactly black/white and very
    /// colorful at the same time. Therefore the closer a color we construct
    /// comes to black/white, the more we tone down the color, using the
    /// chroma attenuator as a multiplier that does this.
    pub fn chroma_attenuator(lightness: OklPercent) -> f32 {
        // Unwrap OklPercent to inner f32
        let lightness = lightness.0;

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

    pub fn compute(
        &self,
        accent_brightening: u8,
        accent_chroma: u8,
        accent_hue: u16,
        base_chroma: u8,
        base_hue: u16,
        dynamic_range: u8,
    ) -> ThemeOklch {
        let pick_from_range = ThemeParamsOklch::pick_from_range;

        let bg_1_l = OklPercent(pick_from_range(dynamic_range, &self.bg_1_l_range));
        let bg_2_l = OklPercent(pick_from_range(dynamic_range, &self.bg_2_l_range));
        let bg_3_l = OklPercent(pick_from_range(dynamic_range, &self.bg_3_l_range));
        let bg_acc_l = OklPercent(pick_from_range(accent_brightening, &self.bg_acc_l_range));
        let bg_mg_l = OklPercent(pick_from_range(dynamic_range, &self.bg_mg_l_range));
        let fg_1_l = OklPercent(self.fg_1_l);
        let fg_1_veil_l = OklPercent(self.fg_1_l);
        let fg_2_l = OklPercent(self.fg_2_l);
        let fg_3_l = OklPercent(self.fg_3_l);
        let fg_acc_l = OklPercent(self.fg_acc_l);
        let fg_mg_l = OklPercent(self.fg_mg_l);
        let mg_acc_l = OklPercent(pick_from_range(accent_brightening, &self.mg_acc_l_range));
        let mg_l = OklPercent(self.mg_l);

        let chroma_attenuator = ThemeParamsOklch::chroma_attenuator;

        let bg_1_c = OkcPercent(base_chroma as f32 * chroma_attenuator(bg_1_l));
        let bg_2_c = OkcPercent(base_chroma as f32 * chroma_attenuator(bg_2_l));
        let bg_3_c = OkcPercent(base_chroma as f32 * chroma_attenuator(bg_3_l));
        // TODO: accent_chroma used to bypass the chroma_attenuator attenuation (when
        //       it was not assigned from the fallback source of base_chroma) – check if the
        //       new behavior (which ALWAYS applies the attenuator) is problematic or somehow
        //       too different.
        let bg_acc_c = OkcPercent(accent_chroma as f32 * chroma_attenuator(bg_acc_l));
        let bg_mg_c = OkcPercent(base_chroma as f32 * chroma_attenuator(bg_mg_l));
        let fg_1_c = OkcPercent(base_chroma as f32 * chroma_attenuator(fg_1_l));
        let fg_1_veil_c = OkcPercent(0.0);
        let fg_2_c = OkcPercent(base_chroma as f32 * chroma_attenuator(fg_2_l));
        let fg_3_c = OkcPercent(base_chroma as f32 * chroma_attenuator(fg_3_l));
        let fg_acc_c = OkcPercent(0.0);
        let fg_mg_c = OkcPercent(base_chroma as f32 * chroma_attenuator(fg_mg_l));
        let mg_c = OkcPercent(base_chroma as f32 * chroma_attenuator(mg_l));
        // TODO: accent_chroma used to bypass the chroma_attenuator attenuation (when
        //       it was not assigned from the fallback source of base_chroma) – check if the
        //       new behavior (which ALWAYS applies the attenuator) is problematic or somehow
        //       too different.
        let mg_acc_c = OkcPercent(accent_chroma as f32 * chroma_attenuator(mg_acc_l));

        let bg_1_h = OkhDegrees(base_hue as f32);
        let bg_2_h = OkhDegrees(base_hue as f32);
        let bg_3_h = OkhDegrees(base_hue as f32);
        let bg_acc_h = OkhDegrees(accent_hue as f32);
        let bg_mg_h = OkhDegrees(base_hue as f32);
        let fg_1_h = OkhDegrees(base_hue as f32);
        let fg_1_veil_h = OkhDegrees(0.0);
        let fg_2_h = OkhDegrees(base_hue as f32);
        let fg_3_h = OkhDegrees(base_hue as f32);
        let fg_acc_h = OkhDegrees(0.0);
        let fg_mg_h = OkhDegrees(base_hue as f32);
        let mg_h = OkhDegrees(base_hue as f32);
        let mg_acc_h = OkhDegrees(accent_hue as f32);

        let fg_1_veil_a = OkaPercent(pick_from_range(dynamic_range, &self.veil_a_range));

        let bg_1 = Oklch::lch(bg_1_l, bg_1_c, bg_1_h);
        let bg_2 = Oklch::lch(bg_2_l, bg_2_c, bg_2_h);
        let bg_3 = Oklch::lch(bg_3_l, bg_3_c, bg_3_h);
        let bg_acc = Oklch::lch(bg_acc_l, bg_acc_c, bg_acc_h);
        let bg_mg = Oklch::lch(bg_mg_l, bg_mg_c, bg_mg_h);
        let fg_1 = Oklch::lch(fg_1_l, fg_1_c, fg_1_h);
        let fg_1_veil = Oklch::lcha(fg_1_veil_l, fg_1_veil_c, fg_1_veil_h, fg_1_veil_a);
        let fg_2 = Oklch::lch(fg_2_l, fg_2_c, fg_2_h);
        let fg_3 = Oklch::lch(fg_3_l, fg_3_c, fg_3_h);
        let fg_acc = Oklch::lch(fg_acc_l, fg_acc_c, fg_acc_h);
        let fg_mg = Oklch::lch(fg_mg_l, fg_mg_c, fg_mg_h);
        let mg = Oklch::lch(mg_l, mg_c, mg_h);
        let mg_acc = Oklch::lch(mg_acc_l, mg_acc_c, mg_acc_h);

        let fg_1_focus_var = self.fg_1_focus_var;
        let fg_3_focus_var = self.fg_3_focus_var;

        ThemeOklch {
            bg_1,
            bg_2,
            bg_3,
            bg_acc,
            bg_mg,
            fg_1,
            fg_1_focus_var,
            fg_1_veil,
            fg_2,
            fg_3,
            fg_3_focus_var,
            fg_acc,
            fg_mg,
            mg,
            mg_acc
        }
    }

    /// Given a range between two float numbers (e.g. 0.0-42.0) and a percent
    /// value (e.g. 50%) this returns the float number on the range at "X%
    /// from A to B" (e.g. 21.0).
    fn pick_from_range(percent: u8, variable: &Range<f32>) -> f32 {
        variable.start + (percent as f32 / 100.0) * (variable.end - variable.start)
    }

    pub fn print_js(&self, constant_name: &str) -> String {
        let bg_1_l_end = &self.bg_1_l_range.end;
        let bg_1_l_start = &self.bg_1_l_range.start;
        let bg_2_l_end = &self.bg_2_l_range.end;
        let bg_2_l_start = &self.bg_2_l_range.start;
        let bg_3_l_end = &self.bg_3_l_range.end;
        let bg_3_l_start = &self.bg_3_l_range.start;
        let bg_acc_l_end = &self.bg_acc_l_range.end;
        let bg_acc_l_start = &self.bg_acc_l_range.start;
        let bg_mg_l_end = &self.bg_mg_l_range.end;
        let bg_mg_l_start = &self.bg_mg_l_range.start;
        let fg_1_focus_var = &self.fg_1_focus_var;
        let fg_1_l = &self.fg_1_l;
        let fg_2_l = &self.fg_2_l;
        let fg_3_focus_var = &self.fg_3_focus_var;
        let fg_3_l = &self.fg_3_l;
        let fg_acc_l = &self.fg_acc_l;
        let fg_mg_l = &self.fg_mg_l;
        let mg_acc_l_end = &self.mg_acc_l_range.end;
        let mg_acc_l_start = &self.mg_acc_l_range.start;
        let mg_l = &self.mg_l;
        let veil_a_range_end = &self.veil_a_range.end;
        let veil_a_range_start = &self.veil_a_range.start;

        formatdoc!(r#"
            const {constant_name} = {{
                background1LightnessRange: [{bg_1_l_start}, {bg_1_l_end}],
                background2LightnessRange: [{bg_2_l_start}, {bg_2_l_end}],
                background3LightnessRange: [{bg_3_l_start}, {bg_3_l_end}],
                backgroundAccentLightnessRange: [{bg_acc_l_start}, {bg_acc_l_end}],
                backgroundMiddlegroundLightnessRange: [{bg_mg_l_start}, {bg_mg_l_end}],
                foreground1FocusVar: '{fg_1_focus_var}',
                foreground1Lightness: {fg_1_l},
                foreground2Lightness: {fg_2_l},
                foreground3FocusVar: '{fg_3_focus_var}',
                foreground3Lightness: {fg_3_l},
                foregroundAccentLightness: {fg_acc_l},
                foregroundMiddlegroundLightness: {fg_mg_l},
                middlegroundAccentLightnessRange: [{mg_acc_l_start}, {mg_acc_l_end}],
                middlegroundLightness: {mg_l},
                veilAlphaRange: [{veil_a_range_start}, {veil_a_range_end}]
            }};
        "#)
    }
}
