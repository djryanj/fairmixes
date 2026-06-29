// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Ordering;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::{
    ProcMultitrack,
    ProcTheme,
    ProcTrack,
    SortDirection
};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum ProcRelease {
    Multitrack(ProcMultitrack),
    Track(ProcTrack)
}

impl ProcRelease {
    pub fn cmp_released_then_title(
        a: &ProcRelease,
        b: &ProcRelease,
        direction: SortDirection
    ) -> Ordering {
        match (a.released(), b.released()) {
            (Some(a_released), Some(b_released)) => {
                let ordering = a_released.cmp(&b_released);
                direction.orient(ordering)
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => ProcRelease::cmp_title(a, b, direction)
        }
    }

    pub fn cmp_title(
        a: &ProcRelease,
        b: &ProcRelease,
        direction: SortDirection
    ) -> Ordering {
        let ordering = a.title().cmp(&b.title());
        direction.orient(ordering)
    }

    pub fn discoverable(&self) -> bool {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.discoverable(),
            ProcRelease::Track(track) => track.discoverable()
        }
    }

    pub fn homepage(&self) -> bool {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.homepage,
            ProcRelease::Track(track) => track.homepage
        }
    }

    pub fn local_page(&self) -> bool {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.local_page,
            ProcRelease::Track(track) => track.local_page
        }
    }

    pub fn released(&self) -> Option<NaiveDate> {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.released,
            ProcRelease::Track(track) => track.released
        }
    }

    pub fn theme(&self) -> &ProcTheme {
        match self {
            ProcRelease::Multitrack(multitrack) => &multitrack.theme,
            ProcRelease::Track(track) => &track.theme
        }
    }

    pub fn title(&self) -> &str {
        match self {
            ProcRelease::Multitrack(multitrack) => &multitrack.title,
            ProcRelease::Track(track) => &track.title
        }
    }

    pub fn unlisted(&self) -> bool {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.unlisted,
            ProcRelease::Track(track) => track.unlisted
        }
    }
}
