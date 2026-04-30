// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ExternalUrl(String);

impl ExternalUrl {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn as_string(&self) -> &String {
        &self.0
    }
}

impl TryFrom<&str> for ExternalUrl {
    type Error = String;

    fn try_from(input: &str) -> Result<ExternalUrl, String> {
        match Url::parse(input) {
            Ok(_) => {
                let external_url = ExternalUrl(input.to_string());
                Ok(external_url)
            }
            Err(err) => Err(err.to_string())
        }
    }
}

impl Display for ExternalUrl {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}
