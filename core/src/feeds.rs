// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};

mod proc_feed_image;
mod proc_feeds;

pub use proc_feed_image::ProcFeedImage;
pub use proc_feeds::ProcFeeds;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub enum Feed {
    Atom,
    MediaRSS,
    PlainRSS,
    PodcastRSS
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum Feeds {
    All,
    Custom(Vec<Feed>),
    Disabled,
    Media,
    Podcast,
    Textual
}

impl Feed {
    // TODO: Probably will need to be eventually superseded with a
    // translatable variant everywhere it is used
    pub fn label(&self) -> &'static str {
        match self {
            Feed::Atom => "Atom",
            Feed::MediaRSS => "Media RSS",
            Feed::PlainRSS => "Plain RSS",
            Feed::PodcastRSS => "Podcast RSS"
        }
    }

    pub fn rss_based(&self) -> bool {
        match self {
            Feed::Atom => false,
            Feed::MediaRSS => true,
            Feed::PlainRSS => true,
            Feed::PodcastRSS => true
        }
    }
}

impl Into<&str> for &Feed {
    fn into(self) -> &'static str {
        match self {
            Feed::Atom => "atom",
            Feed::MediaRSS => "media_rss",
            Feed::PlainRSS => "plain_rss",
            Feed::PodcastRSS => "podcast_rss"
        }
    }
}

impl TryFrom<&str> for Feed {
    type Error = &'static [&'static str];

    fn try_from(key: &str) -> Result<Feed, &'static [&'static str]> {
        match key {
            "atom" => Ok(Feed::Atom),
            "media_rss" => Ok(Feed::MediaRSS),
            "plain_rss" => Ok(Feed::PlainRSS),
            "podcast_rss" => Ok(Feed::PodcastRSS),
            _ => Err(&[
                "atom",
                "media_rss",
                "plain_rss",
                "podcast_rss"
            ])
        }
    }
}

impl Feeds {
    pub const ALL_TYPES: &[Feed] = &[
        Feed::Atom,
        Feed::MediaRSS,
        Feed::PlainRSS,
        Feed::PodcastRSS
    ];

    pub fn any_requested(&self) -> bool {
        match self {
            Feeds::All => true,
            Feeds::Custom(feeds) => !feeds.is_empty(),
            Feeds::Disabled => false,
            Feeds::Media => true,
            Feeds::Podcast => true,
            Feeds::Textual => true,
        }
    }

    pub fn any_rss_requested(&self) -> bool {
        match self {
            Feeds::All => true,
            Feeds::Custom(feeds) => feeds.iter().any(|feed| feed.rss_based()),
            Feeds::Disabled => false,
            Feeds::Media => true,
            Feeds::Podcast => true,
            Feeds::Textual => true,
        }
    }
}

impl Default for Feeds {
    fn default() -> Feeds {
        Feeds::Textual
    }
}

impl From<Vec<Feed>> for Feeds {
    fn from(feeds: Vec<Feed>) -> Feeds {
        Feeds::Custom(feeds)
    }
}

impl TryFrom<&str> for Feeds {
    type Error = &'static [&'static str];

    fn try_from(key: &str) -> Result<Feeds, &'static [&'static str]> {
        match key {
            "all" => Ok(Feeds::All),
            "disabled" => Ok(Feeds::Disabled),
            "media" => Ok(Feeds::Media),
            "podcast" => Ok(Feeds::Podcast),
            "textual" => Ok(Feeds::Textual),
            _ => Err(&[
                "all",
                "disabled",
                "media",
                "podcast",
                "textual"
            ])
        }
    }
}
