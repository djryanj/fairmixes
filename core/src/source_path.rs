// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::MAIN_SEPARATOR_STR;
use std::path::Path;

use crate::Context;

/// Abstraction for all paths inside a site directory, relative to its root,
/// with path separators normalized to '/' (forward slash)
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SourcePath {
    /// A path following these patterns
    // - ""
    // "foo/"
    // "foo/bar/"
    // "foo/bar/baz.ext"
    normalized: String
}

impl SourcePath {
    /// Returns the closest descendant to go from this source dir to
    /// another source dir:
    /// - "foo/" is the closest descendant to go from "" to "foo/bar/" (or "foo/bar/...")
    /// - "foo/bar/" is the closests descendant to go from "foo/" to "foo/bar/baz" (or "foo/bar/baz/...")
    /// - etc.
    pub fn closest_descendant_to_unchecked(&self, other: &SourcePath) -> SourcePath {
        let remainder = other.normalized.strip_prefix(&self.normalized).unwrap();
        let closest_descendant = remainder.split_inclusive('/').nth(1).unwrap();
        SourcePath::new(self.normalized.clone() + closest_descendant)
    }

    pub fn filename_unchecked(&self) -> &str {
        self.normalized.rsplit('/').next().unwrap()
    }

    /// This returns the internally stored, normalized representation, so
    /// something like "", "foo/", "foo/bar/", etc. on platforms where the
    /// separator is the forward slash, otherwise it converts to a backward
    /// slash separated representation, so something
    /// like "", "foo\", "foo\bar\", etc.
    pub fn filesystem_relative(&self) -> String {
        if MAIN_SEPARATOR_STR == "/" {
            self.normalized.clone()
        } else {
            self.normalized.replace('/', MAIN_SEPARATOR_STR)
        }
    }

    pub fn final_dir(&self) -> Option<&str> {
        match self.normalized.is_empty() {
            true => None,
            false => self.normalized.rsplit_terminator('/').next()
        }
    }

    pub fn final_dir_unchecked(&self) -> &str {
        self.normalized.rsplit_terminator('/').next().unwrap()
    }

    pub fn from_absolute_dir_path(context: &Context, path: &Path) -> SourcePath {
        let normalized = path
            .strip_prefix(&context.site_dir)
            .unwrap()
            .iter()
            .map(|os_str| format!("{}/", os_str.to_str().unwrap()))
            .collect::<Vec<String>>()
            .join("");

        SourcePath::new(normalized)
    }

    pub fn from_absolute_file_path(context: &Context, path: &Path) -> SourcePath {
        let normalized = path
            .strip_prefix(&context.site_dir)
            .unwrap()
            .iter()
            .map(|os_str| os_str.to_string_lossy().to_string())
            .collect::<Vec<String>>()
            .join("/");

        SourcePath::new(normalized)
    }

    /// Whether this source path is a direct descendant (child) of
    /// the other source path, or in other terms, whether the other
    /// source path is the direct parent of this source path:
    /// - "foo/" is a direct descendant of ""
    /// - "foo/bar/" is a direct descendant of "foo/"
    /// - "foo/bar/baz.ext" is a direct descendant of "foo/bar/"
    /// - etc.
    pub fn is_direct_descendant_of(&self, other: &SourcePath) -> bool {
        match self.normalized.strip_prefix(&other.normalized) {
            Some(remainder) => {
                let separator_count = remainder.matches('/').count();

                (separator_count == 1 && remainder.ends_with('/')) ||
                (separator_count == 0 && !remainder.is_empty())
            },
            None => false
        }
    }

    pub fn is_root_path(&self) -> bool {
        self.normalized.is_empty()
    }

    pub fn join_dir(&self, dir_name: &str) -> SourcePath {
        let joined = format!("{}{dir_name}/", self.normalized);

        SourcePath::new(joined)
    }

    pub fn join_file(&self, file_name: &str) -> SourcePath {
        let joined = format!("{}{file_name}", self.normalized);

        SourcePath::new(joined)
    }

    pub fn new(normalized: String) -> SourcePath {
        SourcePath {
            normalized
        }
    }

    /// This returns the internally stored, normalized representation, so
    /// something like "", "foo/", "foo/bar/", etc.
    pub fn normalized(&self) -> &str {
        &self.normalized
    }

    // Calling this on a root node returns the same source dir again
    pub fn parent_source_path_unchecked(&self) -> SourcePath {
        if self.normalized.is_empty() {
            SourcePath::root_path()
        } else {
            let last_slash_trimmed = &self.normalized[..self.normalized.len() - 1];

            match last_slash_trimmed.rfind('/') {
                Some(next_last_slash_index) => SourcePath::new(String::from(&last_slash_trimmed[..next_last_slash_index + 1])),
                None => SourcePath::root_path()
            }
        }
    }

    pub fn root_path() -> SourcePath {
        SourcePath {
            normalized: String::new()
        }
    }

    pub fn starts_with(&self, other: &SourcePath) -> bool {
        self.normalized.starts_with(&other.normalized)
    }
}

impl From<&Path> for SourcePath {
    fn from(path: &Path) -> SourcePath {
        SourcePath::new(path.to_string_lossy().to_string())
    }
}
