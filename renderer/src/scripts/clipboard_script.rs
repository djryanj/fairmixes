// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_util::ffs;

use crate::Build;

use super::scope_js;

const CLIPBOARD_JS: &str = include_str!(env!("FAIRCAMP_CLIPBOARD_JS"));
const CLIPBOARD_JS_FILENAME: &str = "clipboard.js";

pub fn generate_clipboard_js(
    build: &mut Build
) -> Result<(), ffs::Error> {
    ffs::write(
        build.dir.join(CLIPBOARD_JS_FILENAME),
        scope_js(CLIPBOARD_JS)
    )?;

    build.reserve_filename(CLIPBOARD_JS_FILENAME);

    Ok(())
}
