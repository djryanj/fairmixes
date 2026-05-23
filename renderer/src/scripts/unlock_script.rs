// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::ProcSite;
use faircamp_util::ffs;
use faircamp_util::url_safe_hash_base64;

use crate::Build;
use crate::paths;

use super::scope_js;

const UNLOCK_JS: &str = include_str!(env!("FAIRCAMP_UNLOCK_JS"));
const UNLOCK_JS_FILENAME: &str = "unlock.js";

pub fn generate_unlock_js(
    build: &mut Build,
    site: &ProcSite
) -> Result<(), ffs::Error> {
    let index_suffix = paths::index_suffix(site);
    let translations = &build.locale.translations;

    let js = UNLOCK_JS
        .replace("{{index_suffix}}", index_suffix.as_str())
        .replace("{{t_download_code_seems_incorrect}}", &translations.download_code_seems_incorrect)
        .replace("{{t_downloads_permalink}}", &translations.downloads_permalink);

    build.asset_hashes.unlock_js = Some(url_safe_hash_base64(&js));

    ffs::write(
        build.dir.join(UNLOCK_JS_FILENAME),
        scope_js(js)
    )?;

    build.reserve_filename(UNLOCK_JS_FILENAME);

    Ok(())
}
