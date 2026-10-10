// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::ThemeParamsOklch;

use super::{DARK, LIGHT};

pub enum ThemeBase {
    Dark,
    Light
}

impl ThemeBase {
    pub fn params(&self) -> ThemeParamsOklch {
        match self {
            ThemeBase::Dark => DARK,
            ThemeBase::Light => LIGHT
        }
    }
}
