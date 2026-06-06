// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

/// Atom specification for reference:
/// - https://validator.w3.org/feed/docs/atom.html (more approachable)
/// - https://datatracker.ietf.org/doc/html/rfc4287 (more formal)

use std::fmt::{Display, Formatter};

use chrono::{DateTime, Utc};
use indoc::formatdoc;

use faircamp_util::ffs;
use faircamp_util::html_escape_outside_attribute;
use faircamp_version::{
    VERSION_WITH_PATCH,
    VERSION_WITH_PATCH_AND_REVISION
};

use faircamp_core::{
    ProcArtist,
    ProcFeedImage,
    ProcSite,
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
    pub published: Option<DateTime<Utc>>,
    pub summary: AtomEntrySummary<'a>,
    pub title: String,
    pub updated: Option<DateTime<Utc>>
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
        site: &ProcSite
    ) -> AtomAuthor {
        let name = artist.name.clone();

        let uri = if artist.local_page {
            let page_url = page_index_url(base_url, &artist.permalink, site);
            Some(page_url)
        } else if let Some(external_url) = &artist.external_page {
            Some(external_url.to_string())
        } else if artist.homepage {
            let index_url = index_url(base_url, site);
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
        site: &ProcSite
    ) -> AtomAuthor {
        let artist = get_artist(site, artist_name);

        let name = artist_name.to_string();

        let uri = if artist.local_page() {
            let page_url = page_index_url(base_url, &artist.permalink().unwrap(), site);
            Some(page_url)
        } else if let Some(external_url) = artist.external_page() {
            Some(external_url.to_string())
        } else if artist.homepage() {
            let index_url = index_url(base_url, site);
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
    prefix: Option<Prefix>,
    site: &ProcSite,
) -> Result<(), ffs::Error> {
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
    // time, and we never know when significant changes happened. We could add
    // an 'updated' field for the site itself as well to remedy this (although
    // it stands to reason that this is a foot-gun for people who forget to
    // update the field and then have their content potentially ignored by
    // feed readers ...)
    let updated = build.invocation_time.to_rfc3339();

    let r_entries = atom_feed.entries
        .iter()
        .map(|atom_entry| {
            render_entry(
                atom_entry,
                base_url,
                build,
                site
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
        page_index_url(base_url, prefix.as_str(), site)
    } else {
        index_url(base_url, site)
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
            <generator uri="https://faircamp.org" version="{VERSION_WITH_PATCH}">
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

    ffs::write(path, xml)
}

fn render_entry(
    atom_entry: &AtomEntry,
    base_url: &SiteUrl,
    build: &Build,
    site: &ProcSite
) -> String {
    let mut entry_children = Vec::new();

    // authors

    for author in &atom_entry.authors {
        let author = render_author(author);
        entry_children.push(author);
    }

    // id

    let page_url = page_index_url(base_url, &atom_entry.permalink, site);
    entry_children.push(format!("<id>{page_url}</id>"));

    // link

    let page_url = page_index_url(base_url, &atom_entry.permalink, site);
    entry_children.push(format!(r#"<link href="{page_url}" rel="alternate"/>"#));

    // published
    // e.g.: <published>2003-12-13T09:17:51-08:00</published>
    // ("Contains the time of the initial creation or first availability of the entry.")
    // (see https://validator.w3.org/feed/docs/atom.html#optionalEntryElements)

    if let Some(published) = &atom_entry.published {
        let published = published.to_rfc3339();
        entry_children.push(format!("<published>{published}</published>"));
    }

    // summary

    match &atom_entry.summary {
        AtomEntrySummary::Plain(plain) => {
            let plain_escaped = html_escape_outside_attribute(plain);
            entry_children.push(format!("<summary>{plain_escaped}</summary>"));
        }
        AtomEntrySummary::None => (),
        AtomEntrySummary::Html(html) => {
            let html_escaped = html_escape_outside_attribute(html);
            entry_children.push(format!(r#"<summary type="html">{html_escaped}</summary>"#));
        }
    }

    // title

    let title_escaped = html_escape_outside_attribute(&atom_entry.title);
    entry_children.push(format!("<title>{title_escaped}</title>"));

    // updated

    let updated = atom_entry.updated
        .as_ref()
        .or(atom_entry.published.as_ref())
        .map(|date_time| date_time.to_rfc3339())
        // updated is a required element so we fall back to the build
        // date/time if we have nothing else. It could be better to leave it
        // out instead, as that would be more correct (even if it goes
        // against the standard). Needs input from people who know more.
        .unwrap_or_else(|| build.invocation_time.to_rfc3339());

    entry_children.push(format!("<updated>{updated}</updated>"));

    // TODO: Link can include things like language, type, enclosure (!), etc.,
    // we maybe should make use of that
    // (see https://validator.w3.org/feed/docs/atom.html#link)

    // TODO: Consider further fields to include in the future
    // See https://validator.w3.org/feed/docs/atom.html#recommendedEntryElements

    let entry_children_joined = entry_children.join("\n");

    format!(r#"<entry>{entry_children_joined}</entry>"#)
}
