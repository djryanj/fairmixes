// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

//! This module contains the building blocks for generating the generic rss,
//! media rss and podcast rss feeds. Each of those respective modules calls
//! this module's functions to render the shared base markup, while adding
//! specific extension markup through closures operating at the channel and
//! item level.
//!
//! RSS 2.0 specification for reference:
//! https://www.rssboard.org/rss-specification

use chrono::{DateTime, Utc};
use indoc::formatdoc;

use faircamp_core::{
    PodcastCategory,
    ProcAudioAsset,
    ProcAudio,
    ProcAudioFormat,
    ProcFeedImage,
    ProcFeeds,
    ProcSite,
    SiteUrl
};
use faircamp_util::ffs;
use faircamp_util::{
    html_double_escape_outside_attribute,
    html_escape_outside_attribute
};
use faircamp_version::{VERSION_WITH_PATCH, VERSION_WITH_PATCH_AND_REVISION};

use crate::{Build, Prefix};
use crate::paths::{
    feed_image_target_filename,
    file_url,
    index_url,
    page_prefix_index_url
};

use super::media_rss;
use super::plain_rss;
use super::podcast_rss;

pub struct RssChannel<'a> {
    pub categories: Vec<&'a PodcastCategory>,
    pub description: RssDescription<'a>,
    pub explicit: bool,
    pub feed_image: &'a Option<ProcFeedImage>,
    pub items: Vec<RssItem<'a>>,
    pub title: &'a str
}

pub enum RssDescription<'a> {
    Html(&'a str),
    None,
    Plain(&'a str)
}

pub struct RssItem<'a> {
    pub audio: Option<RssItemAudio<'a>>,
    pub cover_url: Option<String>,
    pub description: RssDescription<'a>,
    pub explicit: bool,
    pub pub_date: Option<DateTime<Utc>>,
    pub title: String,
    pub url: String
}

pub struct RssItemAudio<'a> {
    pub duration: f32,
    pub size: u64,
    pub source_type: &'a str,
    pub streamable: bool,
    pub url: String
}

/// Render up to three RSS feed (xml) files (Media RSS, Plain RSS, Podcast
/// RSS), as enabled
pub fn render_feeds(
    base_url: &SiteUrl,
    build: &Build,
    feeds: &ProcFeeds,
    prefix: Option<Prefix>,
    rss_channel: &RssChannel,
    site: &ProcSite
) -> Result<(), ffs::Error> {
    if feeds.media_rss {
        media_rss::render_media_rss(
            base_url,
            build,
            prefix,
            rss_channel,
            site
        )?;
    }

    if feeds.plain_rss {
        plain_rss::render_plain_rss(
            base_url,
            build,
            prefix,
            rss_channel,
            site
        )?;
    }

    if feeds.podcast_rss {
        podcast_rss::render_podcast_rss(
            base_url,
            build,
            prefix,
            rss_channel,
            site
        )?;
    }

    Ok(())
}

fn render_item(
    // Specific item-level extension markup added by the caller (e.g. media
    // rss or podcast rss specific markup). A result of Err(()) indicates the
    // item should be discarded entirely because its output would not comply
    // with the specification minimum requirements of the specific feed type.
    render_item_extensions: &mut impl FnMut(&RssItem) -> Option<String>,
    rss_item: &RssItem
) -> Option<String> {
    // Execute closure that may add e.g. media rss or podcast rss specific
    // markup. If the closure returns None it tells us that the specific
    // handler does not want the item rendered at all, e.g. because it is a
    // track without audio (which can not be included in a podcast rss feed
    // at all, the item would not comply with the standard's requirements).
    if let Some(item_extensions) = render_item_extensions(rss_item) {
        let mut item_children = Vec::new();

        // description

        if let RssDescription::Plain(description) = &rss_item.description {
            let description = html_double_escape_outside_attribute(description);
            item_children.push(format!("<description>{description}</description>"));
        } else if let RssDescription::Html(description_html) = &rss_item.description {
            let description = html_escape_outside_attribute(description_html);
            item_children.push(format!("<description>{description}</description>"));
        };

        // guid

        let url = &rss_item.url;
        item_children.push(format!("<guid>{url}</guid>"));

        // link

        let url = &rss_item.url;
        item_children.push(format!("<link>{url}</link>"));

        // pubDate

        if let Some(pub_date) = &rss_item.pub_date {
            let pub_date = pub_date.to_rfc2822();
            item_children.push(format!("<pubDate>{pub_date}</pubDate>"));
        }

        // title

        let title = html_double_escape_outside_attribute(&rss_item.title);
        item_children.push(format!("<title>{title}</title>"));

        // Put everything together

        let item_children_joined = item_children.join("\n");

        let item_xml = format!("<item>{item_children_joined}{item_extensions}</item>");

        Some(item_xml)
    } else {
        None
    }
}

pub fn render_rss(
    base_url: &SiteUrl,
    build: &Build,
    // Specific channel-level extension markup added by the caller (e.g. media
    // rss or podcast rss specific markup).
    channel_extensions: &str,
    // E.g. to pass specific media or podcast namespaces
    extra_namespaces: &[&str],
    feed_url: &str,
    // Specific item-level extension markup added by the caller (e.g. media
    // rss or podcast rss specific markup).
    item_extensions: &mut impl FnMut(&RssItem) -> Option<String>,
    prefix: Option<Prefix>,
    rss_channel: &RssChannel,
    site: &ProcSite
) -> String {
    let description = if let RssDescription::Plain(description) = &rss_channel.description {
        html_double_escape_outside_attribute(description)
    } else if let RssDescription::Html(description_html) = &rss_channel.description {
        html_escape_outside_attribute(description_html)
    } else {
        // TODO: Eventually find something better to fallback to.
        // Note that this is a mandatory field in RSS (https://www.rssboard.org/rss-specification#requiredChannelElements)
        format!("Faircamp {VERSION_WITH_PATCH}")
    };

    let items = rss_channel.items
        .iter()
        .filter_map(|rss_item| {
            render_item(
                item_extensions,
                &rss_item
            )
        })
        .collect::<Vec<String>>()
        .join("\n");

    let page_url = if let Some(prefix) = prefix {
        page_prefix_index_url(base_url, prefix, site)
    } else {
        index_url(base_url, site)
    };

    let title_escaped = html_double_escape_outside_attribute(rss_channel.title);

    let image = if let Some(feed_image) = rss_channel.feed_image {
        let target_filename = feed_image_target_filename(feed_image);
        let url = file_url(base_url, target_filename);

        let edge_size = feed_image.edge_size;

        let image_title = match &feed_image.description {
            Some(description) => html_double_escape_outside_attribute(description),
            None => title_escaped.clone()
        };

        formatdoc!(r#"
            <image>
                <height>{edge_size}</height>
                <link>{page_url}</link>
                <title>{image_title}</title>
                <url>{url}</url>
                <width>{edge_size}</width>
            </image>
        "#)
    } else {
        String::new()
    };

    let last_build_date = build.invocation_time.to_rfc2822();
    let language_code = &build.locale.language_code;

    let extra_namespaces = extra_namespaces.join(" ");

    // Note that atom:link inside <channel> is not something that points to an
    // atom feed (we use it to point back to an RSS feed after all), but
    // instead just a piece of functionality we borrow from the atom
    // specification to include a link to the feed itself inside an RSS feed
    // (which natively does not offer such functionality). See also
    // https://www.rssboard.org/rss-profile#namespace-elements-atom-link
    formatdoc!(r#"
        <?xml version="1.0" encoding="UTF-8"?>
        <rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom" {extra_namespaces}>
            <channel>
                <atom:link href="{feed_url}" rel="self" type="application/rss+xml"/>
                <description>{description}</description>
                <generator>Faircamp {VERSION_WITH_PATCH_AND_REVISION}</generator>
                {image}
                <language>{language_code}</language>
                <lastBuildDate>{last_build_date}</lastBuildDate>
                <link>{page_url}</link>
                <title>{title_escaped}</title>
                {channel_extensions}
                {items}
            </channel>
        </rss>
    "#)
}

/// Right now this selects an MP3 asset that is closest to an average bitrate
/// of 135Kbps, if any is present.
pub fn select_suitable_audio_asset(track_audio: &ProcAudio) -> Option<&ProcAudioAsset> {
    pub const PREFERRED_AVERAGE_MP3_BITRATE: u16 = 135;

    struct Selection<'a> {
        asset: &'a ProcAudioAsset,
        /// How far away we are from our ideal format (less is better)
        distance: u16
    }

    let mut selection_option: Option<Selection> = None;

    for audio_asset in &track_audio.assets {
        if audio_asset.stream {
            // We currently only consider mp3 for RSS feed audio, but maybe we
            // can eventually (or already?) consider Opus (or something else)
            // as well?
            if let ProcAudioFormat::Mp3 { bitrate } = &audio_asset.format {
                if let Some(selection) = &selection_option {
                    if let Some(range) = bitrate {
                        let average_bitrate = (range.start() + range.end()) / 2;
                        let distance = PREFERRED_AVERAGE_MP3_BITRATE.abs_diff(average_bitrate);

                        if distance < selection.distance {
                            selection_option = Some(Selection {
                                asset: audio_asset,
                                distance
                            });
                        }
                    }
                } else {
                    let distance = if let Some(range) = bitrate {
                        let average_bitrate = (range.start() + range.end()) / 2;
                        PREFERRED_AVERAGE_MP3_BITRATE.abs_diff(average_bitrate)
                    } else {
                        u16::MAX
                    };

                    selection_option = Some(Selection {
                        asset: audio_asset,
                        distance
                    });
                }
            }
        }
    }

    selection_option.map(|selection| selection.asset)
}
