// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};
use std::ops::Deref;

use sanitize_filename::sanitize;

#[derive(Clone, Debug)]
pub struct FilesystemSafeString(String);

impl FilesystemSafeString {
    pub fn new_unchecked(string: String) -> FilesystemSafeString {
        FilesystemSafeString(string)
    }

    pub fn validate(string: &str) -> Result<(), String> {
        let sanitized = sanitize(string);

        if string == sanitized {
            Ok(())
        } else {
            Err(sanitized)
        }
    }
}

impl Deref for FilesystemSafeString {
    type Target = String;

    fn deref(&self) -> &String {
        &self.0
    }
}

impl Display for FilesystemSafeString {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl TryFrom<&str> for FilesystemSafeString {
    type Error = String;

    fn try_from(string: &str) -> Result<FilesystemSafeString, String> {
        let sanitized = sanitize(string);

        if string == sanitized {
            Ok(FilesystemSafeString(string.to_string()))
        } else {
            Err(sanitized)
        }
    }
}
