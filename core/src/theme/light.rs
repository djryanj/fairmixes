// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::ThemeParamsOklch;

pub const LIGHT: ThemeParamsOklch = ThemeParamsOklch {
    bg_1_l_range: 92.34..100.0,
    bg_2_l_range: 82.0..92.34,
    bg_3_l_range: 70.0..84.0,
    bg_acc_l_range: 28.0..48.0,
    bg_mg_l_range: 60.0..67.0,
    fg_1_focus_var: "--fg-3",
    fg_1_l: 0.0,
    fg_2_l: 20.0,
    fg_3_focus_var: "--bg-mg",
    fg_3_l: 40.0,
    fg_acc_l: 100.0,
    fg_mg_l: 45.0,
    mg_acc_l_range: 28.0..48.0,
    mg_l: 50.0,
    veil_a_range: 3.0..4.0
};
