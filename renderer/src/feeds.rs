// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{Build, Catalog, Feeds};
use faircamp_translations::Translations;

mod atom;
mod generic_rss;
mod media_rss;
mod podcast_rss;
mod rss;

pub const ATOM_FILENAME: &str = "feed.atom";
pub const GENERIC_RSS_FILENAME: &str = "feed.rss";
pub const MEDIA_RSS_FILENAME: &str = "media.rss";
pub const PODCAST_RSS_FILENAME: &str = "podcast.rss";

/// Generate all enabled feeds, writing them to the build directory.
pub fn generate(build: &mut Build, catalog: &Catalog) {
    if catalog.feeds.atom {
        atom::atom(build, catalog);
        build.reserve_filename(ATOM_FILENAME);
    }

    if catalog.feeds.generic_rss {
        generic_rss::generic_rss(build, catalog);
        build.reserve_filename(GENERIC_RSS_FILENAME);
    }

    if catalog.feeds.media_rss {
        media_rss::media_rss(build, catalog);
        build.reserve_filename(MEDIA_RSS_FILENAME);
    }

    if catalog.feeds.podcast_rss {
        podcast_rss::podcast_rss(build, catalog);
        build.reserve_filename(PODCAST_RSS_FILENAME);
    }
}

/// <link> tags to be placed in the <head> of the page to point browser to
/// available feeds for the site.
pub fn meta_link_tags(
    feeds: &Feeds,
    root_prefix: &str,
    translations: &Translations
) -> String {
    let mut tags = Vec::new();

    if feeds.atom {
        tags.push(format!(r#"
            <link rel="alternate" type="application/atom+xml" title="Atom" href="{root_prefix}{ATOM_FILENAME}">
        "#));
    }

    if feeds.generic_rss {
        let t_generic_rss = &translations.generic_rss;
        tags.push(format!(r#"
            <link rel="alternate" type="application/rss+xml" title="{t_generic_rss}" href="{root_prefix}{GENERIC_RSS_FILENAME}">
        "#));
    }

    if feeds.media_rss {
        tags.push(format!(r#"
            <link rel="alternate" type="application/rss+xml" title="Media RSS" href="{root_prefix}{MEDIA_RSS_FILENAME}">
        "#));
    }

    if feeds.podcast_rss {
        tags.push(format!(r#"
            <link rel="alternate" type="application/rss+xml" title="Podcast RSS" href="{root_prefix}{PODCAST_RSS_FILENAME}">
        "#));
    }

    tags.join("\n")
}
