// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Ordering;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::{
    Asc,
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
    pub fn cmp_released_desc_then_title_asc(
        a: &ProcRelease,
        b: &ProcRelease
    ) -> Ordering {
        match (a.released(), b.released()) {
            (Some(a_released), Some(b_released)) => b_released.cmp(&a_released),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => ProcRelease::cmp_title(a, b, Asc)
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

    pub fn featured(&self) -> bool {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.featured(),
            ProcRelease::Track(track) => track.featured()
        }
    }

    pub fn homepage(&self) -> bool {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.homepage,
            ProcRelease::Track(track) => track.homepage
        }
    }

    pub fn public(&self) -> bool {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.public(),
            ProcRelease::Track(track) => track.public()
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

}
