// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};
use url::Url;

/// Download links only support full URLs (e.g. https://example.com) as target
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DownloadLink {
    pub label: String,
    pub url: String
}

impl DownloadLink {
    pub fn new(
        label: impl Into<String>,
        url: impl Into<String>
    ) -> Result<DownloadLink, String> {
        let url = url.into();

        match Url::parse(&url) {
            Ok(_) => {
                let download_link = DownloadLink {
                    label: label.into(),
                    url
                };

                Ok(download_link)
            }
            Err(err) => Err(err.to_string())
        }
    }
}
