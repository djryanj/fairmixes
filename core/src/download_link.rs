// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};
use url::Url;

/// Download links only support full URLs (e.g. https://example.com) as target
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DownloadLink {
    pub label: Option<String>,
    pub url: String
}

impl DownloadLink {
    pub fn label(&self) -> &str {
        // Remove "https://", "mailto://", etc. for the label
        self.url
            .split_once("://")
            .unwrap()
            .1
    }

    pub fn labelled_url(
        label: impl Into<String>,
        url: impl Into<String>
    ) -> DownloadLink {
        DownloadLink {
            label: Some(label.into()),
            url: url.into()
        }
    }

    pub fn parse(value: &str) -> Option<DownloadLink> {
        let token_count = value.split_whitespace().count();

        let last_token = value.split_whitespace().last().unwrap();
        let last_token_url_result = Url::parse(last_token);

        if last_token_url_result.is_ok() {
            if token_count > 1 {
                let (leading, _) = value.rsplit_once(char::is_whitespace).unwrap();
                let label = leading.trim();

                Some(DownloadLink::labelled_url(label, last_token))
            } else {
                Some(DownloadLink::url(last_token))
            }
        } else if token_count > 1 {
            let first_token = value.split_whitespace().next().unwrap();
            let first_token_url_result = Url::parse(first_token);

            if first_token_url_result.is_ok() {
                let (_, trailing) = value.split_once(char::is_whitespace).unwrap();
                let label = trailing.trim();

                Some(DownloadLink::labelled_url(label, last_token))
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn url(url: impl Into<String>) -> DownloadLink {
        DownloadLink {
            label: None,
            url: url.into()
        }
    }
}

impl Into<String> for &DownloadLink {
    fn into(self) -> String {
        let url = &self.url;

        if let Some(label) = &self.label {
            format!("{label} {url}")
        } else {
            url.to_string()
        }
    }
}
