// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Ordering;

/// Sorting for tracks uses a standardized comparison function that takes in
/// the two items to be compared as well as a sort direction.
pub type Comparison<T> = fn(&T, &T, SortDirection) -> Ordering;

/// We always implement cmp_* functions in ascending order, but finally apply
/// a sort direction to conditionally reverse the direction where applies.
#[derive(Clone, Copy)]
pub enum SortDirection {
    Asc,
    Desc
}

pub use SortDirection::{Asc, Desc};

impl SortDirection {
    pub fn inverse(&self) -> SortDirection {
        match self {
            Asc => Desc,
            Desc => Asc
        }
    }

    /// Any comparison in rust defaults to ascending order, hence this this is
    /// also the way in which all comparisons in Faircamp are implemented.
    /// Consequently, we can take the result of any of our comparisons and
    /// either leave it untouched (Asc) or reverse it (Desc). This is what
    /// orient() is for, used at the end of each of our cmp_* functions.
    pub fn orient(&self, ordering: Ordering) -> Ordering {
        match self {
            Asc => ordering,
            Desc => ordering.reverse()
        }
    }
}
