// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::ThemeParamsOklch;

use super::{DARK, LIGHT};

pub enum ThemeBase {
    Dark,
    Light
}

impl ThemeBase {
    pub fn from_key(key: &str) -> Option<ThemeBase> {
        match key {
            "dark" => Some(ThemeBase::Dark),
            "light" => Some(ThemeBase::Light),
            _ => None
        }
    }

    pub fn params(&self) -> ThemeParamsOklch {
        match self {
            ThemeBase::Dark => DARK,
            ThemeBase::Light => LIGHT
        }
    }

    pub fn to_key(&self) -> &'static str {
        match self {
            ThemeBase::Dark => "dark",
            ThemeBase::Light => "light"
        }
    }
}
