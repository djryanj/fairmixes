// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{MAIN_SEPARATOR_STR, Path};

use crate::Context;

#[derive(Clone, Debug, PartialEq)]
pub struct SourceDir {
    /// Basically "", "foo/", "foo/bar/", etc.
    with_trailing_slash: String
}

impl SourceDir {
    /// Returns the closest descendant to go from this source dir to
    /// another source dir:
    /// - "foo/" is the closest descendant to go from "" to "foo/bar/" (or "foo/bar/...")
    /// - "foo/bar/" is the closests descendant to go from "foo/" to "foo/bar/baz" (or "foo/bar/baz/...")
    /// - etc.
    pub fn closest_descendant_to_unchecked(&self, other: &SourceDir) -> SourceDir {
        let remainder = other.with_trailing_slash.strip_prefix(&self.with_trailing_slash).unwrap();
        let closest_descendant = remainder.split_inclusive('/').nth(1).unwrap();
        SourceDir::new(self.with_trailing_slash.clone() + closest_descendant)
    }

    /// This returns the internally stored, with_trailing_slash representation, so
    /// something like "", "foo/", "foo/bar/", etc. on platforms where the
    /// separator is the forward slash, otherwise it converts to a backward
    /// slash separated representation, so something
    /// like "", "foo\", "foo\bar\", etc.
    pub fn filesystem_relative(&self) -> String {
        if MAIN_SEPARATOR_STR == "/" {
            self.with_trailing_slash.clone()
        } else {
            self.with_trailing_slash.replace('/', MAIN_SEPARATOR_STR)
        }
    }

    pub fn from_absolute_path(context: &Context, path: &Path) -> SourceDir {
        let with_trailing_slash = path
            .strip_prefix(&context.catalog_dir)
            .unwrap()
            .iter()
            .map(|os_str| format!("{}/", os_str.to_str().unwrap()))
            .collect::<Vec<String>>()
            .join("");

        SourceDir::new(with_trailing_slash)
    }

    pub fn last_component(&self) -> Option<&str> {
        match self.with_trailing_slash.is_empty() {
            true => None,
            false => self.with_trailing_slash.rsplit_terminator('/').next()
        }
    }

    /// Whether this source dir is a direct descendant (child) of
    /// the other source dir, or in other terms, whether the other
    /// source dir is the direct parent of this source dir:
    /// - "foo/" is direct descendant of ""
    /// - "foo/bar/" is direct descendant of "foo/"
    /// - etc.
    pub fn is_direct_descendant_of(&self, other: &SourceDir) -> bool {
        match self.with_trailing_slash.strip_prefix(&other.with_trailing_slash) {
            Some(remainder) => remainder.matches('/').count() == 1,
            None => false
        }
    }

    pub fn is_root_path(&self) -> bool {
        self.with_trailing_slash.is_empty()
    }

    pub fn join(&self, slug: &str) -> SourceDir {
        let joined = format!("{}{}/", self.with_trailing_slash, slug);
        SourceDir::new(joined)
    }

    pub fn last_component_unchecked(&self) -> &str {
        self.with_trailing_slash.rsplit_terminator('/').next().unwrap()
    }

    pub fn new(with_trailing_slash: String) -> SourceDir {
        SourceDir {
            with_trailing_slash
        }
    }

    // Calling this on a root node returns the same source dir again
    pub fn parent_site_path_unchecked(&self) -> SourceDir {
        if self.with_trailing_slash.is_empty() {
            SourceDir::root_path()
        } else {
            let last_slash_trimmed = &self.with_trailing_slash[..self.with_trailing_slash.len() - 1];

            match last_slash_trimmed.rfind('/') {
                Some(next_last_slash_index) => SourceDir::new(String::from(&last_slash_trimmed[..next_last_slash_index + 1])),
                None => SourceDir::root_path()
            }
        }
    }

    pub fn root_path() -> SourceDir {
        SourceDir {
            with_trailing_slash: String::new()
        }
    }

    pub fn starts_with(&self, other: &SourceDir) -> bool {
        self.with_trailing_slash.starts_with(&other.with_trailing_slash)
    }

    /// This returns the internally stored, with_trailing_slash representation, so
    /// something like "", "foo/", "foo/bar/", etc.
    pub fn with_trailing_slash(&self) -> &str {
        &self.with_trailing_slash
    }
}
