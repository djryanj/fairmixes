// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::ThemeParamsOklch;

const BG_3_L: f32 = 32.0;

pub const DARK: ThemeParamsOklch = ThemeParamsOklch {
    bg_1_l_range: 21.56..0.0,
    bg_2_l_range: 26.0..21.56,
    bg_3_l_range: BG_3_L..BG_3_L,
    bg_acc_l_range: BG_3_L..48.0,
    bg_mg_l_range: 41.0..41.0,
    fg_1_focus_var: "--fg-3",
    fg_1_l: 100.0,
    fg_2_l: 86.0,
    fg_3_focus_var: "--fg-1",
    fg_3_l: 72.0,
    fg_acc_l: 100.0,
    fg_mg_l: 61.0,
    mg_acc_l_range: 48.0..60.0,
    mg_l: 50.0,
    veil_a_range: 2.0..6.0
};
