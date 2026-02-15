// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};

use crate::Price;

/// This is the "proto-version" of DownloadAccessBundle, which for us stores just
/// the general setting that is supplied through "release_download_access"
/// and "track_download_access" in the manifests. When we store download
/// access settings on discrete instances of Release or Track, we combine
/// this information with payment, price and/or unlock info and form the
/// final DownloadAccessBundle enum (see the assemble() method).
#[derive(Clone, Debug)]
pub enum DownloadAccess {
    Code,
    Disabled,
    External { link: String },
    Free,
    Paycurtain
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum DownloadAccessBundle {
    Code {
        download_codes: Vec<String>,
        unlock_info: Option<String>
    },
    Disabled,
    External {
        link: String
    },
    Free,
    Paycurtain {
        price: Price,
        payment_info: Option<String>,
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ExtraDownloads {
    pub bundled: bool,
    pub separate: bool
}

impl DownloadAccess {
    pub fn disabled_or_external(&self) -> bool {
        match self {
            DownloadAccess::Code |
            DownloadAccess::Free |
            DownloadAccess::Paycurtain => false,
            DownloadAccess::Disabled |
            DownloadAccess::External { .. } => true
        }
    }
}

impl DownloadAccessBundle {
    /// Combines DownloadAccess with payment, price and/or unlock info
    /// in order to form the final DownloadAccessBundle data.
    pub fn assemble(
        download_access: &DownloadAccess,
        download_codes: &Vec<String>,
        payment_info: &Option<String>,
        price: &Price,
        unlock_info: &Option<String>
    ) -> DownloadAccessBundle {
        match download_access {
            DownloadAccess::Code => DownloadAccessBundle::Code {
                download_codes: download_codes.clone(),
                unlock_info: unlock_info.clone()
            },
            DownloadAccess::Disabled => DownloadAccessBundle::Disabled,
            DownloadAccess::External { link } => DownloadAccessBundle::External { link: link.clone() },
            DownloadAccess::Free => DownloadAccessBundle::Free,
            DownloadAccess::Paycurtain => DownloadAccessBundle::Paycurtain {
                payment_info: payment_info.clone(),
                price: price.clone()
            }
        }
    }
}

impl ExtraDownloads {
    pub const BUNDLED: ExtraDownloads = ExtraDownloads { bundled: true, separate: false };
    pub const DISABLED: ExtraDownloads = ExtraDownloads { bundled: false, separate: false };
    pub const SEPARATE: ExtraDownloads = ExtraDownloads { bundled: false, separate: true };
}
