// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub enum Visibility {
    Featured,
    Offline,
    Public,
    Unlisted
}

impl Visibility {
    pub const ALL_KEYS: [&'static str; 4] = [
        "featured",
        "offline",
        "public",
        "unlisted"
    ];

    pub fn featured(&self) -> bool {
        match self {
            Visibility::Featured => true,
            Visibility::Offline => false,
            Visibility::Public => false,
            Visibility::Unlisted => false
        }
    }

    pub fn offline(&self) -> bool {
        match self {
            Visibility::Featured => false,
            Visibility::Offline => true,
            Visibility::Public => false,
            Visibility::Unlisted => false
        }
    }

    pub fn online(&self) -> bool {
        match self {
            Visibility::Featured => true,
            Visibility::Offline => false,
            Visibility::Public => true,
            Visibility::Unlisted => true
        }
    }

    pub fn public(&self) -> bool {
        match self {
            Visibility::Featured => true,
            Visibility::Offline => false,
            Visibility::Public => true,
            Visibility::Unlisted => false
        }
    }

    pub fn unlisted(&self) -> bool {
        match self {
            Visibility::Featured => false,
            Visibility::Offline => false,
            Visibility::Public => false,
            Visibility::Unlisted => true
        }
    }
}

impl Default for Visibility {
    fn default() -> Visibility {
        Visibility::Featured
    }
}

impl Into<&str> for &Visibility {
    fn into(self) -> &'static str {
        match self {
            Visibility::Featured => "featured",
            Visibility::Offline => "offline",
            Visibility::Public => "public",
            Visibility::Unlisted => "unlisted"
        }
    }
}

impl TryFrom<&str> for Visibility {
    type Error = &'static [&'static str];

    fn try_from(key: &str) -> Result<Visibility, &'static [&'static str]> {
        match key {
            "featured" => Ok(Visibility::Featured),
            "offline" => Ok(Visibility::Offline),
            "public" => Ok(Visibility::Public),
            "unlisted" => Ok(Visibility::Unlisted),
            _ => Err(&["featured", "offline", "public", "unlisted"])
        }
    }
}
