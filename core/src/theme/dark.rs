// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::ThemeParamsOklch;

const B3_L: f32 = 32.0;

pub const DARK: ThemeParamsOklch = ThemeParamsOklch {
    b_acc_l_range: B3_L..48.0,
    b_m_l_range: 41.0..41.0,
    b1_l_range: 21.56..0.0,
    b2_l_range: 26.0..21.56,
    b3_l_range: B3_L..B3_L,
    f_acc_l: 100.0,
    f_m_l: 61.0,
    f1_focus_var: "--f3",
    f1_l: 100.0,
    f2_l: 86.0,
    f3_focus_var: "--f1",
    f3_l: 72.0,
    m_acc_l_range: 48.0..60.0,
    m_l: 50.0,
    veil_a_range: 2.0..6.0
};
