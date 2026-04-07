// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::ProcSite;
use faircamp_util::ffs;

use crate::Build;

mod browser;
mod clipboard;
mod embeds;
mod player;

use browser::generate_browser_js;
use clipboard::generate_clipboard_js;
use embeds::generate_embeds_js;
use player::generate_player_js;

pub fn generate(
    build: &mut Build,
    site: &ProcSite
) -> Result<(), ffs::Error> {
    generate_browser_js(build, site)?;
    generate_clipboard_js(build)?;
    generate_player_js(build)?;

    if site.embeds_requested() {
        generate_embeds_js(build)?;
    }

    Ok(())
}

/// Escapes `'` as `\'` and `\` as `\\`
fn js_escape_inside_single_quoted_string(string: &str) -> String {
    string
        .replace('\\', "\\\\")
        .replace('\'', "\\'")
}
