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
    pub fn domain_name(&self) -> &str {
        // Remove "http(s)://"
        let without_scheme = self.url.split_once("://").unwrap().1;

        match without_scheme.split_once('/') {
            Some((domain_name, _)) => domain_name,
            None => without_scheme
        }
    }

    pub fn label(&self) -> &str {
        match &self.label {
            Some(label) => label,
            None => self.domain_name()
        }
    }

    pub fn parse(value: &str) -> Option<DownloadLink> {
        let token_count = value.split_whitespace().count();

        let last_token = value.split_whitespace().last().unwrap();
        let last_token_url_result = Url::parse(last_token);

        if last_token_url_result.is_ok() {
            let url = last_token;

            let download_link = if token_count > 1 {
                let (leading, _) = value.rsplit_once(char::is_whitespace).unwrap();
                let label = leading.trim();

                DownloadLink::with_label(label, url)
            } else {
                DownloadLink::with_url(url)
            };

            Some(download_link)
        } else if token_count > 1 {
            let first_token = value.split_whitespace().next().unwrap();
            let first_token_url_result = Url::parse(first_token);

            if first_token_url_result.is_ok() {
                let url = first_token;

                let (_, trailing) = value.split_once(char::is_whitespace).unwrap();
                let label = trailing.trim();

                let download_link = DownloadLink::with_label(label, url);

                Some(download_link)
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn with_label(
        label: impl Into<String>,
        url: impl Into<String>
    ) -> DownloadLink {
        DownloadLink {
            label: Some(label.into()),
            url: url.into()
        }
    }

    pub fn with_url(
        url: impl Into<String>
    ) -> DownloadLink {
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
