// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Hash, Serialize)]
pub enum Waveforms {
    Absolute,
    Disabled,
    Relative
}

impl Waveforms {
    pub fn disabled(&self) -> bool {
        match self {
            Waveforms::Absolute => false,
            Waveforms::Disabled => true,
            Waveforms::Relative => false
        }
    }

    pub fn enabled(&self) -> bool {
        match self {
            Waveforms::Absolute => true,
            Waveforms::Disabled => false,
            Waveforms::Relative => true
        }
    }

    pub fn key(&self) -> &'static str {
        match self {
            Waveforms::Absolute => "absolute",
            Waveforms::Disabled => "disabled",
            Waveforms::Relative => "relative"
        }
    }

    pub fn relative(&self) -> bool {
        match self {
            Waveforms::Absolute => false,
            Waveforms::Disabled => false,
            Waveforms::Relative => true
        }
    }
}

impl Default for Waveforms {
    fn default() -> Waveforms {
        Waveforms::Relative
    }
}

impl TryFrom<&str> for Waveforms {
    type Error = ();

    fn try_from(key: &str) -> Result<Waveforms, ()> {
        match key {
            "absolute" => Ok(Waveforms::Absolute),
            "disabled" => Ok(Waveforms::Disabled),
            "relative" => Ok(Waveforms::Relative),
            _ => Err(())
        }
    }
}
