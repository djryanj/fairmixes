// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_util::ffs;
use faircamp_util::url_safe_hash_base64;

use crate::Build;

const THEMING_WIDGET_CSS: &str = include_str!(env!("FAIRCAMP_THEMING_WIDGET_CSS"));

const SITE_CSS: &str = include_str!(env!("FAIRCAMP_SITE_CSS"));
const SITE_CSS_FILENAME: &str = "site.css";

pub fn generate_site_css(build: &mut Build)-> Result<(), ffs::Error>  {
    let mut css = String::from(SITE_CSS);

    if build.theming_widget {
        css.push_str(THEMING_WIDGET_CSS);
    }

    build.asset_hashes.site_css = Some(url_safe_hash_base64(&css));

    ffs::write(
        build.dir.join(SITE_CSS_FILENAME),
        css
    )?;

    build.reserve_filename(SITE_CSS_FILENAME);

    Ok(())
}
