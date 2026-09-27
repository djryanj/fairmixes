// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};
use url::Url;

/// Links support both full URLs (e.g. https://example.com) as well as anchor
/// references (e.g. #example) as their target
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Link {
    pub anchor: bool,
    pub label: Option<String>,
    pub target: String
}

impl Link {
    /// Build new link from anchor
    pub fn anchor(anchor: impl Into<String>) -> Link {
        Link {
            anchor: true,
            label: None,
            target: anchor.into()
        }
    }

    /// Return a user-supplied or derived label
    pub fn label(&self) -> &str {
        match &self.label {
            Some(label) => label,
            None => {
                if self.anchor {
                    &self.target
                } else {
                    // Remove "https://", "mailto://", etc. for the label
                    self.target
                        .split_once("://")
                        .unwrap()
                        .1
                }
            }
        }
    }

    /// Build new link from labelled anchor
    pub fn labelled_anchor(
        anchor: impl Into<String>,
        label: impl Into<String>
    ) -> Link {
        Link {
            anchor: true,
            label: Some(label.into()),
            target: anchor.into()
        }
    }

    /// Build new link from labelled url
    pub fn labelled_url(
        label: impl Into<String>,
        url: impl Into<String>
    ) -> Link {
        Link {
            anchor: false,
            label: Some(label.into()),
            target: url.into()
        }
    }

    pub fn parse(value: &str) -> Option<Link> {
        let token_count = value.split_whitespace().count();

        let last_token = value.split_whitespace().last().unwrap();
        let last_token_url_result = Url::parse(last_token);

        if last_token_url_result.is_ok() {
            if token_count > 1 {
                let (leading, _) = value.rsplit_once(char::is_whitespace).unwrap();
                let label = leading.trim();

                Some(Link::labelled_url(label, last_token))
            } else {
                Some(Link::url(last_token))
            }
        } else if token_count > 1 {
            let first_token = value.split_whitespace().next().unwrap();
            let first_token_url_result = Url::parse(first_token);

            if first_token_url_result.is_ok() {
                let (_, trailing) = value.split_once(char::is_whitespace).unwrap();
                let label = trailing.trim();

                Some(Link::labelled_url(label, last_token))
            } else if last_token.starts_with('#') {
                let (leading, _) = value.rsplit_once(char::is_whitespace).unwrap();
                let label = leading.trim();

                Some(Link::labelled_anchor(last_token, label))
            } else if first_token.starts_with('#') {
                let (_, trailing) = value.split_once(char::is_whitespace).unwrap();
                let label = trailing.trim();

                Some(Link::labelled_anchor(first_token, label))
            } else {
                None
            }
        } else if last_token.starts_with('#') {
            Some(Link::anchor(last_token))
        } else {
            None
        }
    }

    /// Build new link from labelled url
    pub fn url(url: impl Into<String>) -> Link {
        Link {
            anchor: false,
            label: None,
            target: url.into()
        }
    }
}

impl Into<String> for &Link {
    fn into(self) -> String {
        let target = &self.target;

        if let Some(label) = &self.label {
            format!("{label} {target}")
        } else {
            target.to_string()
        }
    }
}
