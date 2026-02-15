// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Feeds {
    pub atom: bool,
    pub generic_rss: bool,
    pub media_rss: bool,
    pub podcast_rss: bool
}

impl Feeds {
    pub const ALL: Feeds = Feeds {
        atom: true,
        generic_rss: true,
        media_rss: false, // TODO: Change to true once media rss is implemented
        podcast_rss: true
    };

    pub const ATOM_ONLY: Feeds = Feeds {
        atom: true,
        generic_rss: false,
        media_rss: false,
        podcast_rss: false
    };

    pub const DEFAULT: Feeds = Feeds {
        atom: true,
        generic_rss: true,
        media_rss: false, // TODO: Change to true once media rss is implemented
        podcast_rss: false
    };

    pub const DISABLED: Feeds = Feeds {
        atom: false,
        generic_rss: false,
        media_rss: false,
        podcast_rss: false
    };

    pub const GENERIC_RSS_ONLY: Feeds = Feeds {
        atom: false,
        generic_rss: true,
        media_rss: false,
        podcast_rss: false
    };

    pub const MEDIA_RSS_ONLY: Feeds = Feeds {
        atom: false,
        generic_rss: false,
        media_rss: false, // TODO: Change to true once media rss is implemented
        podcast_rss: false
    };

    pub const PODCAST_RSS_ONLY: Feeds = Feeds {
        atom: false,
        generic_rss: false,
        media_rss: false,
        podcast_rss: true
    };

    /// Whether any type of feed is enabled
    pub fn any_requested(&self) -> bool {
        self.atom ||
        self.generic_rss ||
        self.media_rss ||
        self.podcast_rss
    }

    /// Whether any type of RSS feed (Generic RSS, Media RSS or Podcast RSS)
    /// was requested
    pub fn any_rss_requested(&self) -> bool {
        self.generic_rss ||
        self.media_rss ||
        self.podcast_rss
    }
}
