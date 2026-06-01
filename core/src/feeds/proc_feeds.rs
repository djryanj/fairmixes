// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};

use crate::{Feed, Feeds};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcFeeds {
    pub atom: bool,
    pub media_rss: bool,
    pub plain_rss: bool,
    pub podcast_rss: bool
}

impl ProcFeeds {
    /// Whether any type of feed is enabled
    pub fn any_requested(&self) -> bool {
        self.atom ||
        self.media_rss ||
        self.plain_rss ||
        self.podcast_rss
    }

    /// Whether any type of RSS feed (Media RSS, Plain RSS or Podcast RSS)
    /// was requested
    pub fn any_rss_requested(&self) -> bool {
        self.media_rss ||
        self.plain_rss ||
        self.podcast_rss
    }
}

impl From<Feeds> for ProcFeeds {
    fn from(feeds: Feeds) -> ProcFeeds {
        let mut atom = false;
        let mut media_rss = false;
        let mut plain_rss = false;
        let mut podcast_rss = false;

        match feeds {
            Feeds::All => {
                atom = true;
                media_rss = true;
                plain_rss = true;
                podcast_rss = true;
            }
            Feeds::Custom(feeds) => {
                for feed in feeds {
                    match feed {
                        Feed::Atom => atom = true,
                        Feed::MediaRSS => media_rss = true,
                        Feed::PlainRSS => plain_rss = true,
                        Feed::PodcastRSS => podcast_rss = true
                    }
                }
            }
            Feeds::Disabled => { }
            Feeds::Media => {
                media_rss = true;
                podcast_rss = true;
            }
            Feeds::Podcast => {
                podcast_rss = true;
            }
            Feeds::Textual => {
                atom = true;
                plain_rss = true;
            }
        }

        ProcFeeds {
            atom,
            media_rss,
            plain_rss,
            podcast_rss
        }
    }
}
