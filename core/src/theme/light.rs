// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::ThemeParamsOklch;

pub const LIGHT: ThemeParamsOklch = ThemeParamsOklch {
    b_acc_l_range: 28.0..48.0,
    b_m_l_range: 60.0..67.0,
    b1_l_range: 92.34..100.0,
    b2_l_range: 82.0..92.34,
    b3_l_range: 70.0..84.0,
    f_acc_l: 100.0,
    f_m_l: 45.0,
    f1_focus_var: "--f3",
    f1_l: 0.0,
    f2_l: 20.0,
    f3_focus_var: "--b-m",
    f3_l: 40.0,
    m_acc_l_range: 28.0..48.0,
    m_l: 50.0,
    veil_a_range: 3.0..4.0
};
