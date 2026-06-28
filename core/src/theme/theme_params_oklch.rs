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
/// - b = back/background
/// - f = front/foreground
/// - m = middle/middleground
/// - a = alpha
/// - c = chroma
/// - l = lightness
/// - h = hue
/// - acc = accent
pub struct ThemeParamsOklch {
    pub b_acc_l_range: Range<f32>,
    pub b_m_l_range: Range<f32>,
    pub b1_l_range: Range<f32>,
    pub b2_l_range: Range<f32>,
    pub b3_l_range: Range<f32>,
    pub f_acc_l: f32,
    pub f_m_l: f32,
    pub f1_focus_var: &'static str,
    pub f1_l: f32,
    pub f2_l: f32,
    pub f3_focus_var: &'static str,
    pub f3_l: f32,
    pub m_acc_l_range: Range<f32>,
    pub m_l: f32,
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
        accent_chroma: Option<u8>,
        accent_hue: Option<u16>,
        base_chroma: u8,
        base_hue: u16,
        dynamic_range: u8,
    ) -> ThemeOklch {
        let pick_from_range = ThemeParamsOklch::pick_from_range;

        let b_acc_l = OklPercent(pick_from_range(accent_brightening, &self.b_acc_l_range));
        let b_m_l = OklPercent(pick_from_range(dynamic_range, &self.b_m_l_range));
        let b1_l = OklPercent(pick_from_range(dynamic_range, &self.b1_l_range));
        let b2_l = OklPercent(pick_from_range(dynamic_range, &self.b2_l_range));
        let b3_l = OklPercent(pick_from_range(dynamic_range, &self.b3_l_range));
        let f_acc_l = OklPercent(self.f_acc_l);
        let f_m_l = OklPercent(self.f_m_l);
        let f1_l = OklPercent(self.f1_l);
        let f1_veil_l = OklPercent(self.f1_l);
        let f2_l = OklPercent(self.f2_l);
        let f3_l = OklPercent(self.f3_l);
        let m_acc_l = OklPercent(pick_from_range(accent_brightening, &self.m_acc_l_range));
        let m_l = OklPercent(self.m_l);

        let chroma_attenuator = ThemeParamsOklch::chroma_attenuator;

        // TODO: accent_chroma used to bypass the chroma_attenuator attenuation (when
        //       it was not assigned from the fallback source of base_chroma) – check if the
        //       new behavior (which ALWAYS applies the attenuator) is problematic or somehow
        //       too different.
        let b_acc_c = OkcPercent(accent_chroma.unwrap_or(base_chroma) as f32 * chroma_attenuator(b_acc_l));
        let b_m_c = OkcPercent(base_chroma as f32 * chroma_attenuator(b_m_l));
        let b1_c = OkcPercent(base_chroma as f32 * chroma_attenuator(b1_l));
        let b2_c = OkcPercent(base_chroma as f32 * chroma_attenuator(b2_l));
        let b3_c = OkcPercent(base_chroma as f32 * chroma_attenuator(b3_l));
        let f_acc_c = OkcPercent(0.0);
        let f_m_c = OkcPercent(base_chroma as f32 * chroma_attenuator(f_m_l));
        let f1_c = OkcPercent(base_chroma as f32 * chroma_attenuator(f1_l));
        let f1_veil_c = OkcPercent(0.0);
        let f2_c = OkcPercent(base_chroma as f32 * chroma_attenuator(f2_l));
        let f3_c = OkcPercent(base_chroma as f32 * chroma_attenuator(f3_l));
        let m_c = OkcPercent(base_chroma as f32 * chroma_attenuator(m_l));
        // TODO: accent_chroma used to bypass the chroma_attenuator attenuation (when
        //       it was not assigned from the fallback source of base_chroma) – check if the
        //       new behavior (which ALWAYS applies the attenuator) is problematic or somehow
        //       too different.
        let m_acc_c = OkcPercent(accent_chroma.unwrap_or(base_chroma) as f32 * chroma_attenuator(m_acc_l));

        let b_acc_h = OkhDegrees(accent_hue.unwrap_or(base_hue) as f32);
        let b_m_h = OkhDegrees(base_hue as f32);
        let b1_h = OkhDegrees(base_hue as f32);
        let b2_h = OkhDegrees(base_hue as f32);
        let b3_h = OkhDegrees(base_hue as f32);
        let f_acc_h = OkhDegrees(0.0);
        let f_m_h = OkhDegrees(base_hue as f32);
        let f1_h = OkhDegrees(base_hue as f32);
        let f1_veil_h = OkhDegrees(0.0);
        let f2_h = OkhDegrees(base_hue as f32);
        let f3_h = OkhDegrees(base_hue as f32);
        let m_h = OkhDegrees(base_hue as f32);
        let m_acc_h = OkhDegrees(accent_hue.unwrap_or(base_hue) as f32);

        let f1_veil_a = OkaPercent(pick_from_range(dynamic_range, &self.veil_a_range));

        let b_acc = Oklch::lch(b_acc_l, b_acc_c, b_acc_h);
        let b_m = Oklch::lch(b_m_l, b_m_c, b_m_h);
        let b1 = Oklch::lch(b1_l, b1_c, b1_h);
        let b2 = Oklch::lch(b2_l, b2_c, b2_h);
        let b3 = Oklch::lch(b3_l, b3_c, b3_h);
        let f_acc = Oklch::lch(f_acc_l, f_acc_c, f_acc_h);
        let f_m = Oklch::lch(f_m_l, f_m_c, f_m_h);
        let f1 = Oklch::lch(f1_l, f1_c, f1_h);
        let f1_veil = Oklch::lcha(f1_veil_l, f1_veil_c, f1_veil_h, f1_veil_a);
        let f2 = Oklch::lch(f2_l, f2_c, f2_h);
        let f3 = Oklch::lch(f3_l, f3_c, f3_h);
        let m = Oklch::lch(m_l, m_c, m_h);
        let m_acc = Oklch::lch(m_acc_l, m_acc_c, m_acc_h);

        let f1_focus_var = self.f1_focus_var;
        let f3_focus_var = self.f3_focus_var;

        ThemeOklch {
            b_acc,
            b_m,
            b1,
            b2,
            b3,
            f_acc,
            f_m,
            f1,
            f1_focus_var,
            f1_veil,
            f2,
            f3,
            f3_focus_var,
            m,
            m_acc
        }
    }

    /// Given a range between two float numbers (e.g. 0.0-42.0) and a percent
    /// value (e.g. 50%) this returns the float number on the range at "X%
    /// from A to B" (e.g. 21.0).
    fn pick_from_range(percent: u8, variable: &Range<f32>) -> f32 {
        variable.start + (percent as f32 / 100.0) * (variable.end - variable.start)
    }

    pub fn print_js(&self, constant_name: &str) -> String {
        let b_acc_l_end = &self.b_acc_l_range.end;
        let b_acc_l_start = &self.b_acc_l_range.start;
        let b_m_l_end = &self.b_m_l_range.end;
        let b_m_l_start = &self.b_m_l_range.start;
        let b1_l_end = &self.b1_l_range.end;
        let b1_l_start = &self.b1_l_range.start;
        let b2_l_end = &self.b2_l_range.end;
        let b2_l_start = &self.b2_l_range.start;
        let b3_l_end = &self.b3_l_range.end;
        let b3_l_start = &self.b3_l_range.start;
        let f_acc_l = &self.f_acc_l;
        let f_m_l = &self.f_m_l;
        let f1_focus_var = &self.f1_focus_var;
        let f1_l = &self.f1_l;
        let f2_l = &self.f2_l;
        let f3_focus_var = &self.f3_focus_var;
        let f3_l = &self.f3_l;
        let m_acc_l_end = &self.m_acc_l_range.end;
        let m_acc_l_start = &self.m_acc_l_range.start;
        let m_l = &self.m_l;
        let veil_a_range_end = &self.veil_a_range.end;
        let veil_a_range_start = &self.veil_a_range.start;

        formatdoc!(r#"
            const {constant_name} = {{
                bAccLRange: [{b_acc_l_start}, {b_acc_l_end}],
                bMgLRange: [{b_m_l_start}, {b_m_l_end}],
                b1LRange: [{b1_l_start}, {b1_l_end}],
                b2LRange: [{b2_l_start}, {b2_l_end}],
                b3LRange: [{b3_l_start}, {b3_l_end}],
                f1FocusVar: '{f1_focus_var}',
                fAccL: {f_acc_l},
                fMgL: {f_m_l},
                f1L: {f1_l},
                f2L: {f2_l},
                f3FocusVar: '{f3_focus_var}',
                f3L: {f3_l},
                mAccLRange: [{m_acc_l_start}, {m_acc_l_end}],
                mL: {m_l},
                veilARange: [{veil_a_range_start}, {veil_a_range_end}]
            }};
        "#)
    }
}
