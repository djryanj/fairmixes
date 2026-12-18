// SPDX-FileCopyrightText: 2026 fairmixes contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_core::ProcSite;
use faircamp_util::ffs;
use faircamp_util::{
    js_escape_inside_single_quoted_string,
    url_safe_hash_base64
};

use crate::Build;

use super::scope_js;

const OFFLINE_JS: &str = include_str!(env!("FAIRCAMP_OFFLINE_JS"));
const OFFLINE_JS_FILENAME: &str = "offline.js";

const SERVICE_WORKER_JS: &str = include_str!(env!("FAIRCAMP_SW_JS"));
const SERVICE_WORKER_JS_FILENAME: &str = "sw.js";

pub const MANIFEST_FILENAME: &str = "manifest.webmanifest";

pub fn generate_offline_js(
    build: &mut Build,
    site: &ProcSite
) -> Result<(), ffs::Error> {
    let language_code = &build.locale.language_code;
    let t = |text: &str| js_escape_inside_single_quoted_string(text);

    let t_cleared = t(faircamp_translations::fairmixes_offline_cleared(language_code));
    let t_download = t(faircamp_translations::fairmixes_offline_download(language_code));
    let t_downloading = t(faircamp_translations::fairmixes_offline_downloading(language_code));
    let t_list_heading = t(faircamp_translations::fairmixes_offline_list_heading(language_code));
    let t_close = t(faircamp_translations::fairmixes_offline_close(language_code));
    let t_save = t(faircamp_translations::fairmixes_offline_save(language_code));
    let t_saved = t(faircamp_translations::fairmixes_offline_saved(language_code));
    let t_update_available = t(faircamp_translations::fairmixes_offline_update_available(language_code));
    let t_paused = t(faircamp_translations::fairmixes_offline_paused(language_code));
    let t_ready = t(faircamp_translations::fairmixes_offline_ready(language_code));
    let t_remove = t(faircamp_translations::fairmixes_offline_remove(language_code));
    let t_resume = t(faircamp_translations::fairmixes_offline_resume(language_code));
    let t_stale = t(faircamp_translations::fairmixes_offline_stale(language_code));
    let t_unavailable = t(faircamp_translations::fairmixes_offline_unavailable(language_code));
    let t_update = t(faircamp_translations::fairmixes_offline_update(language_code));

    let mut js = formatdoc!("
        const OFFLINE_JS_T = {{
            cleared: '{t_cleared}',
            download: '{t_download}',
            downloading: percent => '{t_downloading}'.replace('{{xxx}}', percent),
            listHeading: '{t_list_heading}',
            close: '{t_close}',
            save: '{t_save}',
            saved: '{t_saved}',
            updateAvailable: '{t_update_available}',
            paused: size => '{t_paused}'.replace('{{xxx}}', size),
            ready: size => '{t_ready}'.replace('{{xxx}}', size),
            remove: '{t_remove}',
            resume: '{t_resume}',
            stale: '{t_stale}',
            unavailable: '{t_unavailable}',
            update: '{t_update}'
        }};
    ");

    js.push_str(OFFLINE_JS);

    build.asset_hashes.offline_js = Some(url_safe_hash_base64(&js));

    ffs::write(
        build.dir.join(OFFLINE_JS_FILENAME),
        scope_js(js)
    )?;

    build.reserve_filename(OFFLINE_JS_FILENAME);

    ffs::write(
        build.dir.join(SERVICE_WORKER_JS_FILENAME),
        SERVICE_WORKER_JS
    )?;

    build.reserve_filename(SERVICE_WORKER_JS_FILENAME);

    let name = json_string(&site.title);

    ffs::write(
        build.dir.join(MANIFEST_FILENAME),
        formatdoc!(r#"
            {{
                "name": {name},
                "short_name": {name},
                "start_url": "./index.html",
                "scope": "./",
                "display": "standalone",
                "icons": [
                    {{ "src": "favicon.svg", "sizes": "any", "type": "image/svg+xml", "purpose": "any" }},
                    {{ "src": "favicon_light.png", "sizes": "32x32", "type": "image/png" }}
                ]
            }}
        "#)
    )?;

    build.reserve_filename(MANIFEST_FILENAME);

    Ok(())
}

fn json_string(text: &str) -> String {
    let mut out = String::from("\"");

    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if (control as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", control as u32)),
            other => out.push(other)
        }
    }

    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::json_string;

    #[test]
    fn json_string_escapes_what_json_requires() {
        assert_eq!(json_string("DJ \"Mixes\"\\\n"), "\"DJ \\\"Mixes\\\"\\\\\\n\"");
        assert_eq!(json_string("a\u{1}b"), "\"a\\u0001b\"");
        assert_eq!(json_string("Åke"), "\"Åke\"");
    }
}
