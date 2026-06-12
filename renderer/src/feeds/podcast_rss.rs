// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Specification from the Podcast Standards Project as reference:
//! https://github.com/Podcast-Standards-Project/PSP-1-Podcast-RSS-Specification
//!
//! Podcast RSS feed technical requirements (Apple)
//! https://podcasters.apple.com/support/823-podcast-requirements
//!
//! "A Podcaster’s Guide to RSS" (Apple)
//! https://help.apple.com/itc/podcasts_connect/#/itcb54353390
//!
//! "Podcast de facto Standard" (podcast-standard.org)
//! https://podcast-standard.org/itunes_tags/
//!
//! Apple Podcasts Categories (2019 Update)
//! https://www.buzzsprout.com/blog/apple-podcast-categories

use indoc::formatdoc;
use uuid::Uuid;

use faircamp_core::{
    ProcSite,
    SiteUrl
};
use faircamp_util::ffs;
use faircamp_util::{
    html_escape_inside_attribute,
    html_escape_outside_attribute
};

use crate::{Build, Prefix};
use crate::paths::{
    feed_image_target_filename,
    file_url
};

use super::PODCAST_RSS_FILENAME;
use super::rss::{RssChannel, RssItem};
use super::rss::render_rss;

// Used to compute the podcast's guid.
// See https://github.com/Podcastindex-org/podcast-namespace/blob/main/docs/1.0.md#guid
const PODCAST_NAMESPACE_UUID: &str = "ead4c236-bf58-58c6-a2c6-a6b28d128cb6";

pub fn render_item_extensions(rss_item: &RssItem) -> Option<String> {
    if let Some(rss_item_audio) = &rss_item.audio {
        if !rss_item_audio.streamable {
            // A podcast item without (streamable) audio is probably not
            // valid, so we currently don't render these at all
            return None;
        }

        let mut extensions = Vec::new();

        // enclosure

        let size = rss_item_audio.size;
        let source_type = &rss_item_audio.source_type;
        let url = &rss_item_audio.url;

        let enclosure = format!(r#"<enclosure length="{size}" type="{source_type}" url="{url}"/>"#);

        extensions.push(enclosure);

        // itunes:explicit

        let value = if rss_item.explicit { "true" } else { "false" };
        let itunes_explicit = format!(r#"<itunes:explicit>{value}</itunes:explicit>"#);

        extensions.push(itunes_explicit);

        // itunes:duration

        // The passed and used/interpolated duration is in seconds
        let duration = rss_item_audio.duration;
        let itunes_duration = format!(r#"<itunes:duration>{duration}</itunes:duration>"#);
        extensions.push(itunes_duration);

        // itunes:image (optional for items, only required for channel)

        if let Some(cover_url) = &rss_item.cover_url {
            let itunes_image = format!(r#"<itunes:image href="{cover_url}"/>"#);
            extensions.push(itunes_image);
        }

        // TODO: Consider further items for future implementation:
        // https://github.com/Podcast-Standards-Project/PSP-1-Podcast-RSS-Specification?tab=readme-ov-file#required-item-elements

        Some(extensions.join("\n"))
    } else {
        None
    }
}

pub fn render_podcast_rss(
    base_url: &SiteUrl,
    build: &Build,
    prefix: Option<Prefix>,
    rss_channel: &RssChannel,
    site: &ProcSite
) -> Result<(), ffs::Error> {
    let rss_feed_path = if let Some(prefix) = prefix {
        format!("{prefix}{PODCAST_RSS_FILENAME}")
    } else {
        PODCAST_RSS_FILENAME.to_string()
    };

    let rss_feed_url = file_url(base_url, rss_feed_path);

    let mut extensions = Vec::new();

    // itunes:author (recommended but optional)

    // TODO: Why are we taking this from the site? Even if the artist is the index page
    // the relevant author might be some artist on whatever we are actually generating the
    // feed for here?
    // TODO: Maybe we want to offer a podcast.author property to expose this
    // explicitly? (but evaluate the concrete usecase/need for this)
    if let Some(artist) = site.artists
        .iter()
        .find(|artist| artist.homepage)
    {
        let name_escaped = html_escape_outside_attribute(&artist.name);
        let itunes_author = format!("<itunes:author>{name_escaped}</itunes:author>");
        extensions.push(itunes_author);
    }

    // itunes:category

    for category in &rss_channel.categories {
        let category_escaped = html_escape_inside_attribute(&category.category);

        let itunes_category = if let Some(subcategory) = &category.subcategory {
            let subcategory_escaped = html_escape_inside_attribute(subcategory);

            formatdoc!(r#"
                <itunes:category text="{category_escaped}">
                    <itunes:category text="{subcategory_escaped}"/>
                </itunes:category>
            "#)
        } else {
            format!(r#"<itunes:category text="{category_escaped}"/>"#)
        };

        extensions.push(itunes_category);
    }

    // itunes:explicit

    let value = if rss_channel.explicit { "true" } else { "false" };
    let itunes_explicit = format!(r#"<itunes:explicit>{value}</itunes:explicit>"#);

    extensions.push(itunes_explicit);

    // itunes::image

    if let Some(feed_image) = &rss_channel.feed_image {
        let target_filename = feed_image_target_filename(feed_image);
        let url = file_url(base_url, target_filename);

        let itunes_image = format!(r#"<itunes:image href="{url}"/>"#);

        extensions.push(itunes_image);
    } else {
        // TODO: Apple's podcast spec dictates that there MUST be an
        // itunes:image tag, i.e. we need to formally handle this here (or in
        // general) (if we decide to make procedural covers optional as
        // well). We could for instance generate/utilize a very, very neutral
        // faircamp default cover image, this could even be baked into the
        // application at compile time (include_bytes(...) or such) and then
        // written to the build.
    }

    let namespace_uuid = Uuid::parse_str(PODCAST_NAMESPACE_UUID).unwrap();
    let normalized_url = base_url.without_scheme_and_trailing_slash();
    let guid = Uuid::new_v5(&namespace_uuid, normalized_url.as_bytes());
    let podcast_guid = format!(r#"<podcast:guid>{guid}</podcast:guid>"#);
    extensions.push(podcast_guid);

    // TODO: Consider futher items for future implementation:
    // - Podcasting 2.0 specification
    // - https://github.com/Podcast-Standards-Project/PSP-1-Podcast-RSS-Specification?tab=readme-ov-file#required-channel-elements

    let channel_extensions = extensions.join("\n");

    let extra_namespaces = &[
        r#"xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd""#,
        r#"xmlns:podcast="https://podcastindex.org/namespace/1.0""#
    ];

    let xml = render_rss(
        base_url,
        build,
        &channel_extensions,
        extra_namespaces,
        &rss_feed_url,
        &mut render_item_extensions,
        prefix,
        rss_channel,
        site
    );

    let path = if let Some(prefix) = prefix {
        build.dir.join(prefix.as_str()).join(PODCAST_RSS_FILENAME)
    } else {
        build.dir.join(PODCAST_RSS_FILENAME)
    };

    ffs::write(path, xml)
}
