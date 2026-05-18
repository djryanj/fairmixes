// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_util::ffs;

use crate::Build;

use super::scope_js;

const ADAPTIVE_THEME_JS: &str = include_str!(env!("FAIRCAMP_ADAPTIVE_THEME_JS"));
const ADAPTIVE_THEME_JS_FILENAME: &str = "adaptive_theme.js";

pub fn generate_adaptive_theme_js(
    build: &mut Build
) -> Result<(), ffs::Error> {
    ffs::write(
        build.dir.join(ADAPTIVE_THEME_JS_FILENAME),
        scope_js(ADAPTIVE_THEME_JS)
    )?;

    build.reserve_filename(ADAPTIVE_THEME_JS_FILENAME);

    Ok(())
}
