// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::{Path, PathBuf};

use serde_derive::{Deserialize, Serialize};

use crate::BookmarkData;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(from = "&Path", into = "PathBuf")]
pub struct SiteBookmark {
    pub found: bool,
    pub site_dir: PathBuf,
    pub title: Option<String>,
    pub url: Option<String>
}

impl SiteBookmark {
    pub fn new(site_dir: impl Into<PathBuf>) -> SiteBookmark {
        let site_dir: PathBuf = site_dir.into();

        let found = site_dir.exists();
        let (title, url) = SiteBookmark::probe_title_and_url(&site_dir);

        SiteBookmark {
            found,
            site_dir,
            title,
            url
        }
    }

    fn probe_title_and_url(site_dir: &Path) -> (Option<String>, Option<String>) {
        let site_manifest_path = site_dir.join("site.eno");

        let mut title = None;
        let mut url = None;

        if let Ok(content) = fs::read_to_string(site_manifest_path) {
            if let Ok(document) = enolib::parse(&content) {
                for element in document.elements() {
                    match element.key() {
                        "base_url" |
                        "site.base_url" => {
                            if let Ok(field) = element.as_field() {
                                if let Ok(result) = field.value() {
                                    if let Some(value) = result {
                                        url = Some(value.to_string())
                                    }
                                }
                            }
                        }
                        "title" |
                        "site.title" => {
                            if let Ok(field) = element.as_field() {
                                if let Ok(result) = field.value() {
                                    if let Some(value) = result {
                                        title = Some(value.to_string())
                                    }
                                }
                            }
                        }
                        _ => ()
                    }
                }
            }
        }

        (title, url)
    }
}

impl From<&Path> for SiteBookmark {
    fn from(path: &Path) -> SiteBookmark {
        SiteBookmark::new(path)
    }
}

impl Into<PathBuf> for SiteBookmark {
    fn into(self) -> PathBuf {
        self.site_dir
    }
}

impl From<&SiteBookmark> for BookmarkData {
    fn from(site_bookmark: &SiteBookmark) -> BookmarkData {
        let path = site_bookmark.site_dir
            .display()
            .to_string()
            .into();

        let title = site_bookmark.title
            .as_deref()
            .or_else(|| site_bookmark.url.as_deref())
            .unwrap_or("")
            .into();

        BookmarkData {
            path,
            title
        }
    }
}
