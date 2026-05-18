// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_util::ffs;

use crate::Build;

const ADAPTIVE_THEME_CSS: &str = include_str!(env!("FAIRCAMP_ADAPTIVE_THEME_CSS"));
const ADAPTIVE_THEME_CSS_FILENAME: &str = "adaptive_theme.css";

pub fn write_adaptive_theme_css(build: &mut Build) -> Result<(), ffs::Error> {
    ffs::write(
        build.dir.join(ADAPTIVE_THEME_CSS_FILENAME),
        ADAPTIVE_THEME_CSS
    )?;

    build.reserve_filename(ADAPTIVE_THEME_CSS_FILENAME);

    Ok(())
}
