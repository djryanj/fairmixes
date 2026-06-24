// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ops::Deref;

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
            Translation::Reviewed(string) => Translation::Untranslated(string),
            Translation::Unreviewed(string) => Translation::Untranslated(string),
            Translation::Untranslated(string) => Translation::Untranslated(string)
        }
    }

    pub fn is_unreviewed(&self) -> bool {
        match self {
            Translation::Reviewed(_) => false,
            Translation::Unreviewed(_) => true,
            Translation::Untranslated(_) => false
        }
    }

    pub fn is_untranslated(&self) -> bool {
        match self {
            Translation::Reviewed(_) => false,
            Translation::Unreviewed(_) => false,
            Translation::Untranslated(_) => true
        }
    }

    pub fn status(&self) -> &'static str {
        match self {
            Translation::Reviewed(_) => "reviewed",
            Translation::Unreviewed(_) => "unreviewed",
            Translation::Untranslated(_) => "untranslated"
        }
    }
}

impl Deref for Translation {
    type Target = &'static str;

    fn deref(&self) -> &&'static str {
        match self {
            Translation::Reviewed(value) => value,
            Translation::Unreviewed(value) => value,
            Translation::Untranslated(value) => value
        }
    }
}

impl std::fmt::Display for Translation {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let text = match self {
            Translation::Reviewed(value) => value,
            Translation::Unreviewed(value) => value,
            Translation::Untranslated(value) => value
        };

        write!(f, "{}", text)
    }
}
