// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::Feeds;
use faircamp_translations::Translations;

use crate::Prefix;

pub mod atom;
pub mod generic_rss;
pub mod media_rss;
pub mod podcast_rss;
pub mod rss;

pub const ATOM_FILENAME: &str = "feed.atom";
pub const GENERIC_RSS_FILENAME: &str = "feed.rss";
pub const MEDIA_RSS_FILENAME: &str = "media.rss";
pub const PODCAST_RSS_FILENAME: &str = "podcast.rss";

pub use atom::{
    AtomAuthor,
    AtomEntry,
    AtomEntrySummary,
    AtomFeed
};

pub use rss::{
    RssChannel,
    RssDescription,
    RssItem,
    RssItemAudio
};

/// <link> tags to be placed in the <head> of the page to point browser to
/// available feeds for the page.
pub fn meta_link_tags(
    feeds: &Feeds,
    prefix: Prefix,
    translations: &Translations
) -> String {
    let mut tags = Vec::new();

    if feeds.atom {
        tags.push(format!(r#"
            <link rel="alternate" type="application/atom+xml" title="Atom" href="{prefix}{ATOM_FILENAME}">
        "#));
    }

    if feeds.generic_rss {
        let t_generic_rss = &translations.generic_rss;
        tags.push(format!(r#"
            <link rel="alternate" type="application/rss+xml" title="{t_generic_rss}" href="{prefix}{GENERIC_RSS_FILENAME}">
        "#));
    }

    if feeds.media_rss {
        tags.push(format!(r#"
            <link rel="alternate" type="application/rss+xml" title="Media RSS" href="{prefix}{MEDIA_RSS_FILENAME}">
        "#));
    }

    if feeds.podcast_rss {
        tags.push(format!(r#"
            <link rel="alternate" type="application/rss+xml" title="Podcast RSS" href="{prefix}{PODCAST_RSS_FILENAME}">
        "#));
    }

    tags.join("\n")
}
