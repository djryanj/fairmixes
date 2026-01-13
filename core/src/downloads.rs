// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{Overrides, Price};

#[derive(Clone, Debug)]
pub enum DownloadAccess {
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

/// This is the "proto-version" of DownloadAccess, which for us stores just
/// the general setting that is supplied through "release_download_access"
/// and "track_download_access" in the manifests. When we store download
/// access settings on discrete instances of Release or Track, we combine
/// this information with payment, price and/or unlock info and form the
/// final DownloadAccess enum (see the assemble() method).
#[derive(Clone, Debug)]
pub enum DownloadAccessOption {
    Code,
    Disabled,
    External { link: String },
    Free,
    Paycurtain
}

#[derive(Clone, Debug)]
pub struct ExtraDownloads {
    pub bundled: bool,
    pub separate: bool
}

impl DownloadAccessOption {
    /// Combines DownloadAccess with payment, price and/or unlock info
    /// in order to form the final DownloadAccess data.
    pub fn assemble(
        &self,
        overrides: &Overrides,
        price: &Price
    ) -> DownloadAccess {
        match &self {
            DownloadAccessOption::Code => DownloadAccess::Code {
                download_codes: overrides.download_codes.clone(),
                unlock_info: overrides.unlock_info.clone()
            },
            DownloadAccessOption::Disabled => DownloadAccess::Disabled,
            DownloadAccessOption::External { link } => DownloadAccess::External { link: link.clone() },
            DownloadAccessOption::Free => DownloadAccess::Free,
            DownloadAccessOption::Paycurtain => DownloadAccess::Paycurtain {
                payment_info: overrides.payment_info.clone(),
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
