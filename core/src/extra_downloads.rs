// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub enum ExtraDownloads {
    Bundled,
    BundledAndSeparate,
    Disabled,
    Separate
}

impl ExtraDownloads {
    pub fn bundled(&self) -> bool {
        match self {
            ExtraDownloads::Bundled => true,
            ExtraDownloads::BundledAndSeparate => true,
            ExtraDownloads::Disabled => false,
            ExtraDownloads::Separate => false
        }
    }

    pub fn enabled(&self) -> bool {
        match self {
            ExtraDownloads::Bundled => true,
            ExtraDownloads::BundledAndSeparate => true,
            ExtraDownloads::Disabled => false,
            ExtraDownloads::Separate => true
        }
    }

    pub fn separate(&self) -> bool {
        match self {
            ExtraDownloads::Bundled => false,
            ExtraDownloads::BundledAndSeparate => true,
            ExtraDownloads::Disabled => false,
            ExtraDownloads::Separate => true
        }
    }
}

impl Into<&str> for &ExtraDownloads {
    fn into(self) -> &'static str {
        match self {
            ExtraDownloads::Bundled => "bundled",
            ExtraDownloads::BundledAndSeparate => "bundled+separate",
            ExtraDownloads::Disabled => "disabled",
            ExtraDownloads::Separate => "separate"
        }
    }
}

impl TryFrom<&str> for ExtraDownloads {
    type Error = ();

    fn try_from(string: &str) -> Result<ExtraDownloads, ()> {
        match string {
            "bundled" => Ok(ExtraDownloads::Bundled),
            "bundled+separate" => Ok(ExtraDownloads::BundledAndSeparate),
            "disabled" => Ok(ExtraDownloads::Disabled),
            "separate" => Ok(ExtraDownloads::Separate),
            _ => {
                if string.split_once('+').is_some_and(|(left, right)| {
                    let left = left.trim();
                    let right = right.trim();

                    left == "bundled" && right == "separate" ||
                    left == "separate" && right == "bundled"
                }) {
                    Ok(ExtraDownloads::BundledAndSeparate)
                } else {
                    Err(())
                }
            }
        }
    }
}

impl Default for ExtraDownloads {
    fn default() -> ExtraDownloads {
        ExtraDownloads::BundledAndSeparate
    }
}
