// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Media RSS 1.5.1 Specification for reference:
//! https://www.rssboard.org/media-rss

use std::fs;

use faircamp_core::{
    ProcCatalog,
    SiteUrl
};

use crate::{Build, Prefix};
use crate::paths::file_url;

use super::MEDIA_RSS_FILENAME;
use super::rss::{RssChannel, RssItem};
use super::rss::render_rss;

pub fn render_item_extensions(rss_item: &RssItem) -> Result<String, ()> {
    // TODO: Implement
    if let Some(_rss_item_audio) = &rss_item.audio {
        Ok(String::new())
    } else {
        Err(())
    }
}

pub fn render_media_rss(
    base_url: &SiteUrl,
    build: &Build,
    catalog: &ProcCatalog,
    prefix: Option<Prefix>,
    rss_channel: &RssChannel
) {
    let rss_feed_path = if let Some(prefix) = prefix {
        format!("{prefix}{MEDIA_RSS_FILENAME}")
    } else {
        MEDIA_RSS_FILENAME.to_string()
    };

    let rss_feed_url = file_url(base_url, rss_feed_path);

    // TODO: Implement
    let channel_extensions = "";

    let extra_namespaces = &[r#"xmlns:media="http://search.yahoo.com/mrss/""#];

    let xml = render_rss(
        base_url,
        build,
        catalog,
        channel_extensions,
        extra_namespaces,
        &rss_feed_url,
        &mut render_item_extensions,
        prefix,
        rss_channel
    );

    let path = if let Some(prefix) = prefix {
        build.dir.join(prefix.as_str()).join(MEDIA_RSS_FILENAME)
    } else {
        build.dir.join(MEDIA_RSS_FILENAME)
    };

    fs::write(path, xml).unwrap();
}
