// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{BookmarkData, SiteBookmark};

impl From<&SiteBookmark> for BookmarkData {
    fn from(site_bookmark: &SiteBookmark) -> BookmarkData {
        let path = site_bookmark.site_dir
            .display()
            .to_string()
            .into();

        let title = site_bookmark.title
            .as_deref()
            .or_else(|| site_bookmark.url.as_deref())
            .map(|title| title.into())
            .unwrap_or_else(|| {
                let file_name = site_bookmark.site_dir.file_name().unwrap();
                (*file_name.to_string_lossy()).into()
            });

        BookmarkData {
            path,
            title
        }
    }
}
