// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ffi::OsString;

use nanoid::nanoid;

/// Takes an existing filename (that has elsewhere been identified to collide
/// with another file with the same filename) and returns the filename,
/// systematically altered as to resolve the existing collision and ideally
/// avoid further ones.
///
/// Some examples:
/// - "foo"            -> "foo(1)"
/// - "foo.bar"        -> "foo(1).bar"
/// - "foo.bar.baz"    -> "foo(1).bar.baz"
/// - "foo(1)"         -> "foo(2)"
/// - "foo(1).bar"     -> "foo(2).bar"
/// - "foo(1).bar.baz" -> "foo(2).bar.baz"
pub fn deduplicate_filename(filename: &str) -> String {
    fn deduplicate_filestem(filestem: &str) -> String {
        if filestem.ends_with(')') {
            if let Some(index) = filestem.rfind('(') {
                if let Ok(number) = &filestem[(index + 1)..(filestem.len() - 1)].parse::<usize>() {
                    return format!("{}({})", &filestem[..index], number + 1);
                }
            }
        }

        return format!("{filestem}(1)");
    }

    match filename.split_once('.') {
        Some((filestem, extension)) => deduplicate_filestem(filestem) + "." + extension,
        None => deduplicate_filestem(filename)
    }
}

/// Efficient, reusable implementation of the annoying OsString to String conversion
pub fn string_from_os(os_string: OsString) -> String {
    match os_string.into_string() {
        Ok(string) => string,
        Err(os_string) => {
            os_string.to_string_lossy().to_string()
        }
    }
}

pub fn uid() -> String {
    nanoid!(8)
}
