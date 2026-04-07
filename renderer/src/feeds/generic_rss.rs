// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

//! RSS 2.0 specification for reference:
//! https://www.rssboard.org/rss-specification

use faircamp_core::{
    ProcSite,
    SiteUrl
};
use faircamp_util::ffs;

use crate::{Build, Prefix};
use crate::paths::file_url;

use super::GENERIC_RSS_FILENAME;
use super::rss::{RssChannel, RssItem};
use super::rss::render_rss;

pub fn render_generic_rss(
    base_url: &SiteUrl,
    build: &Build,
    prefix: Option<Prefix>,
    rss_channel: &RssChannel,
    site: &ProcSite
) -> Result<(), ffs::Error> {
    let rss_feed_path = if let Some(prefix) = prefix {
        format!("{prefix}{GENERIC_RSS_FILENAME}")
    } else {
        GENERIC_RSS_FILENAME.to_string()
    };

    let rss_feed_url = file_url(base_url, rss_feed_path);

    // The generic RSS feed just re-uses the generic RSS base markup in the
    // rss module, adding nothing at all.
    let channel_extensions = "";

    let extra_namespaces = &[];

    let xml = render_rss(
        base_url,
        build,
        channel_extensions,
        extra_namespaces,
        &rss_feed_url,
        &mut render_item_extensions,
        prefix,
        rss_channel,
        site
    );

    let path = if let Some(prefix) = prefix {
        build.dir.join(prefix.as_str()).join(GENERIC_RSS_FILENAME)
    } else {
        build.dir.join(GENERIC_RSS_FILENAME)
    };

    ffs::write(path, xml)
}

pub fn render_item_extensions(_rss_item: &RssItem) -> Result<String, ()> {
    // The generic RSS feed just re-uses the generic RSS base markup in the
    // rss module, adding nothing at all.
    Ok(String::new())
}
