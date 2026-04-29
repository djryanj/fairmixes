// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ops::Deref;

use crate::{Reviewed, Unreviewed, Untranslated};

/// These variants serve as markers for whether the translation has been
/// checked by at least one native speaker or expert of a given language.
#[derive(Clone, Debug)]
pub enum Translation {
    Reviewed(&'static str),
    Unreviewed(&'static str),
    Untranslated(&'static str)
}

impl Translation {
    pub const fn as_untranslated(&self) -> Translation {
        match self {
            Reviewed(string) => Untranslated(string),
            Unreviewed(string) => Untranslated(string),
            Untranslated(string) => Untranslated(string)
        }
    }

    pub fn is_unreviewed(&self) -> bool {
        match self {
            Reviewed(_) => false,
            Unreviewed(_) => true,
            Untranslated(_) => false
        }
    }

    pub fn is_untranslated(&self) -> bool {
        match self {
            Reviewed(_) => false,
            Unreviewed(_) => false,
            Untranslated(_) => true
        }
    }

    pub fn status(&self) -> &'static str {
        match self {
            Reviewed(_) => "reviewed",
            Unreviewed(_) => "unreviewed",
            Untranslated(_) => "untranslated"
        }
    }
}

impl Deref for Translation {
    type Target = &'static str;

    fn deref(&self) -> &&'static str {
        match self {
            Reviewed(value) => value,
            Unreviewed(value) => value,
            Untranslated(value) => value
        }
    }
}

impl std::fmt::Display for Translation {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let text = match self {
            Reviewed(value) => value,
            Unreviewed(value) => value,
            Untranslated(value) => value
        };

        write!(f, "{}", text)
    }
}
