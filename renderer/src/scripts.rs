// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::ProcSite;
use faircamp_util::ffs;

use crate::Build;

mod adaptive_theme_script;
mod browser_script;
mod clipboard_script;
mod embeds_script;
mod offline_script;
mod player_script;
mod unlock_script;

use adaptive_theme_script::generate_adaptive_theme_js;
use browser_script::generate_browser_js;
use clipboard_script::generate_clipboard_js;
use embeds_script::generate_embeds_js;
use offline_script::generate_offline_js;
use player_script::generate_player_js;
use unlock_script::generate_unlock_js;

pub fn generate(
    build: &mut Build,
    site: &ProcSite
) -> Result<(), ffs::Error> {
    generate_clipboard_js(build)?;
    generate_player_js(build)?;
    generate_offline_js(build, site)?;

    if site.adaptive_theme_requested() {
        generate_adaptive_theme_js(build)?;
    }

    if site.browser_required() {
        generate_browser_js(build, site)?;
    }

    if site.embeds_requested() {
        generate_embeds_js(build)?;
    }

    if site.unlock_requested() {
        generate_unlock_js(build, site)?;
    }

    Ok(())
}

/// We do not use ESM (modules) on generated Faircamp sites for any of
/// the scripts, because doing so would take away the possibility to
/// open and use Faircamp sites directly from disk (file:// protocol).
/// As a consequence, all our scripts operate in the global (window)
/// scope, and we need to wrap them in IIFEs to avoid potential name
/// collisions (e.g. two scripts might define "const exampleButton = (...)"
/// because they both need to reference the same button, or with minified
/// builds we minify each script on its own, so auto-generated variables
/// like "let a,b,c,..." will almost certainly collide in that case).
fn scope_js(js: impl AsRef<str>) -> String {
    let js_str = js.as_ref();
    format!("(()=>{{{js_str}}})();")
}
