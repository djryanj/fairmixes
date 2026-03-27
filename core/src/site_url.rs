// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SiteUrl {
    /// With or without trailing slash, as provided by the user.
    pub user_representation: String,
    /// Always stored normalized to end on trailing slash
    pub with_trailing_slash: String
}

impl SiteUrl {
    pub fn parse(input: &str) -> Result<SiteUrl, String> {
        // Ensure the url has a trailing slash so that further url
        // construction during build is done correctly.
        let with_trailing_slash = match input.ends_with('/') {
            true => input.to_string(),
            false => format!("{input}/")
        };

        match Url::parse(&with_trailing_slash) {
            Ok(_) => {
                let site_url = SiteUrl {
                    user_representation: input.to_string(),
                    with_trailing_slash
                };

                Ok(site_url)
            }
            Err(err) => Err(err.to_string())
        }
    }

    pub fn without_trailing_slash(&self) -> &str {
        &self.with_trailing_slash[..(self.with_trailing_slash.len() - 1)]
    }

    /// Returns this url without http(s):// and without trailing slash.
    pub fn without_scheme_and_trailing_slash(&self) -> &str {
        self.without_trailing_slash()
            .split_once("://")
            .unwrap()
            .1
    }
}

impl Display for SiteUrl {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.user_representation)
    }
}
