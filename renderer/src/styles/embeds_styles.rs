// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_util::ffs;

use crate::Build;

const EMBEDS_CSS: &str = include_str!(env!("FAIRCAMP_EMBEDS_CSS"));
const EMBEDS_CSS_FILENAME: &str = "embeds.css";

pub fn write_embeds_css(build: &mut Build) -> Result<(), ffs::Error> {
    ffs::write(
        build.dir.join(EMBEDS_CSS_FILENAME),
        EMBEDS_CSS
    )?;

    build.reserve_filename(EMBEDS_CSS_FILENAME);

    Ok(())
}
