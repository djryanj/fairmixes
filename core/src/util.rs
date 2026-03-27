// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ffi::OsString;

use nanoid::nanoid;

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
