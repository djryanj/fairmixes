// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use indoc::formatdoc;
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

/// Media that require heavy precomputation (image, audio) are stored in the
/// cache directory, and then copied to the build directory during
/// generation. In order to prevent double space usage, inside the build
/// directory we try to create hard links instead of copies. If hard links
/// can not be created (e.g. because cache and build directory are on
/// different file systems) we just silently fall back to regular copying.
pub fn hard_link_or_copy<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) {
    fs::hard_link(&from, &to)
        .unwrap_or_else(|_| {
            match fs::copy(&from, &to) {
                Ok(_) => (),
                Err(err) => {
                    // In the context of https://codeberg.org/simonrepp/faircamp/issues/235
                    // we're investigating panics related to failures in this
                    // function, we therefore use extra detailed error
                    // reporting right now.
                    let from_display = from.as_ref().display();
                    let from_length = from.as_ref().as_os_str().len();
                    let to_display = to.as_ref().display();
                    let to_length = to.as_ref().as_os_str().len();
                    let message = formatdoc!(r#"
                        ********************************
                        hard_link_or_copy failed both during hard-linking and copying.
                        This is likely a bug and should be reported, including the following details:
                        from: "{from_display}" (OsStr length: {from_length})
                        to: "{to_display}" (OsStr length: {to_length})
                        error: {err}
                    "#);

                    panic!("{message}");
                }
            }
        });
}

/// Efficient, reusable implementation of the annoying OsString to String conversion
pub fn string_from_os(os_string: OsString) -> String {
    match os_string.into_string() {
        Ok(string) => string,
        Err(os_string) => os_string.to_string_lossy().to_string()
    }
}

pub fn uid() -> String {
    nanoid!(8)
}
