// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

/// Atom specification for reference:
/// - https://validator.w3.org/feed/docs/atom.html (more approachable)
/// - https://datatracker.ietf.org/doc/html/rfc4287 (more formal)

use std::fs;

use indoc::formatdoc;

use faircamp_util::html_escape_outside_attribute;
use faircamp_version::{
    VERSION_WITH_PATCH,
    VERSION_WITH_PATCH_AND_REVISION
};

use faircamp_core::{
    ProcArtist,
    ProcCatalog,
    ProcFeedImage,
    SiteUrl
};

use crate::{Build, Prefix};
use crate::get_artist;
use crate::paths::{
    feed_image_target_filename,
    file_url,
    index_url,
    page_index_url
};

use super::ATOM_FILENAME;

/// Atom would also support email for authors but we don't really have/handle
/// that in the vast majority of cases.
pub struct AtomAuthor {
    pub name: String,
    pub uri: Option<String>
}

pub struct AtomEntry<'a> {
    pub authors: Vec<AtomAuthor>,
    pub permalink: String,
    pub summary: AtomEntrySummary<'a>,
    pub title: String
}

pub struct AtomFeed<'a> {
    pub authors: Vec<AtomAuthor>,
    pub entries: Vec<AtomEntry<'a>>,
    pub feed_image: &'a Option<ProcFeedImage>,
    pub subtitle: &'a Option<String>,
    pub title: &'a str
}

pub enum AtomEntrySummary<'a> {
    Html(&'a str),
    None,
    Plain(&'a str)
}

impl AtomAuthor {
    pub fn from_artist(
        artist: &ProcArtist,
        base_url: &SiteUrl,
        catalog: &ProcCatalog
    ) -> AtomAuthor {
        let name = artist.name.clone();

        let uri = if artist.internal_page {
            let page_url = page_index_url(base_url, catalog, &artist.permalink);
            Some(page_url)
        } else if let Some(external_url) = &artist.external_page {
            Some(external_url.to_string())
        } else if artist.index_page {
            let index_url = index_url(base_url, catalog);
            Some(index_url)
        } else {
            None
        };

        AtomAuthor {
            name,
            uri
        }
    }

    pub fn from_lookup(
        artist_name: &str,
        base_url: &SiteUrl,
        catalog: &ProcCatalog
    ) -> AtomAuthor {
        let artist = get_artist(catalog, artist_name);

        let name = artist_name.to_string();

        let uri = if artist.internal_page() {
            let page_url = page_index_url(base_url, catalog, &artist.permalink().unwrap());
            Some(page_url)
        } else if let Some(external_url) = artist.external_page() {
            Some(external_url.to_string())
        } else if artist.index_page() {
            let index_url = index_url(base_url, catalog);
            Some(index_url)
        } else {
            None
        };

        AtomAuthor {
            name,
            uri
        }
    }
}

fn render_author(author: &AtomAuthor) -> String {
    let name_escaped = html_escape_outside_attribute(&author.name);

    let uri = if let Some(uri) = &author.uri {
        format!("<uri>{uri}</uri>")
    } else {
        String::new()
    };

    formatdoc!(r#"
        <author>
            <name>{name_escaped}</name>
            {uri}
        </author>
    "#)
}

pub fn render_feed(
    atom_feed: &AtomFeed,
    base_url: &SiteUrl,
    build: &Build,
    catalog: &ProcCatalog,
    prefix: Option<Prefix>
) {
    let atom_feed_path = if let Some(prefix) = prefix {
        format!("{prefix}{ATOM_FILENAME}")
    } else {
        ATOM_FILENAME.to_string()
    };

    let atom_feed_url = file_url(base_url, atom_feed_path);

    let authors = atom_feed.authors
        .iter()
        .map(render_author)
        .collect::<Vec<String>>()
        .join("\n");

    // TODO: The atom standard specifies atom:updated to be an "instant in
    // time when an entry or feed was modified in a way the publisher
    // considers significant", however right now we only know about the build
    // time, and we never know when significant changes happened. Some form
    // of statefulness in faircamp could change this (for instance) - this
    // would also tie in with similar questions around RSS feeds - e.g. the
    // "published" fields there. (however in general we of course would prefer
    // to avoid statefulness, so this should be carefully weighed off)
    let updated = build.invocation_time.to_rfc3339();

    let r_entries = atom_feed.entries
        .iter()
        .map(|atom_entry| {
            render_entry(
                atom_entry,
                base_url,
                build,
                catalog
            )
        })
        .collect::<Vec<String>>()
        .join("\n");

    // TODO: icon (optional field where we could use a faircamp favicon)
    // "Identifies a small image which provides iconic visual identification for the feed. Icons should be square."
    // <icon>/icon.jpg</icon>
    // (see https://validator.w3.org/feed/docs/atom.html#optionalFeedElements)

    let logo = if let Some(feed_image) = atom_feed.feed_image {
        let target_filename = feed_image_target_filename(feed_image);
        let url = file_url(base_url, target_filename);

        format!("<logo>{url}</logo>")
    } else {
        String::new()
    };

    let id = if let Some(prefix) = prefix {
        page_index_url(base_url, catalog, prefix.as_str())
    } else {
        index_url(base_url, catalog)
    };

    let subtitle = if let Some(subtitle) = atom_feed.subtitle {
        let subtitle_escaped = html_escape_outside_attribute(subtitle);
        format!("<subtitle>{subtitle_escaped}</subtitle>")
    } else {
        String::new()
    };

    let title_escaped = html_escape_outside_attribute(atom_feed.title);

    let xml = formatdoc!(r#"
        <?xml version="1.0" encoding="utf-8"?>
        <feed xmlns="http://www.w3.org/2005/Atom">
            {authors}
            <generator uri="https://simonrepp.com/faircamp" version="{VERSION_WITH_PATCH}">
                Faircamp {VERSION_WITH_PATCH_AND_REVISION}
            </generator>
            <id>{id}</id>
            <link href="{atom_feed_url}" rel="self"/>
            {logo}
            {subtitle}
            <title>{title_escaped}</title>
            <updated>{updated}</updated>
            {r_entries}
        </feed>
    "#);

    let path = if let Some(prefix) = prefix {
        build.dir.join(prefix.as_str()).join(ATOM_FILENAME)
    } else {
        build.dir.join(ATOM_FILENAME)
    };

    fs::write(path, xml).unwrap();
}

fn render_entry(
    atom_entry: &AtomEntry,
    base_url: &SiteUrl,
    build: &Build,
    catalog: &ProcCatalog
) -> String {
    let authors = atom_entry.authors
        .iter()
        .map(render_author)
        .collect::<Vec<String>>()
        .join("\n");

    // TODO: Same as with the updated field on the feed itself - but yet more
    // critical here - we don't know the published date of releases
    // (published as in "first appearance on the site/feed" or "something
    // fundamental about the release was changed so it should be marked
    // as 'updated on xxx'" rather than "first published anywhere
    // (else potentially)"), and this again would require some form of
    // statefulness (if we don't rely on the site operator adding their own
    // published dates, which we probably shouldn't).
    let build_invocation_time_rfc3339 = build.invocation_time.to_rfc3339();

    // TODO: published (optional field which could either use the release `date` or a stateful/user-supplied publishing date we don't have yet)
    // "Contains the time of the initial creation or first availability of the entry."
    // <published>2003-12-13T09:17:51-08:00</published>
    // (see https://validator.w3.org/feed/docs/atom.html#optionalEntryElements)

    let page_url = page_index_url(base_url, catalog, &atom_entry.permalink);

    let summary = match &atom_entry.summary {
        AtomEntrySummary::Plain(plain) => {
            let plain_escaped = html_escape_outside_attribute(plain);
            format!("<summary>{plain_escaped}</summary>")
        }
        AtomEntrySummary::None => String::new(),
        AtomEntrySummary::Html(html) => {
            let html_escaped = html_escape_outside_attribute(html);
            format!(r#"<summary type="html">{html_escaped}</summary>"#)
        }
    };

    let title_escaped = html_escape_outside_attribute(&atom_entry.title);

    // TODO: Link can include things like language, type, enclosure (!), etc.,
    // we maybe should make use of that
    // (see https://validator.w3.org/feed/docs/atom.html#link)

    // TODO: Consider further fields to include in the future
    // See https://validator.w3.org/feed/docs/atom.html#recommendedEntryElements

    formatdoc!(r#"
        <entry>
            {authors}
            <id>{page_url}</id>
            <link href="{page_url}" rel="alternate"/>
            <title>{title_escaped}</title>
            {summary}
            <updated>{build_invocation_time_rfc3339}</updated>
        </entry>
    "#)
}
