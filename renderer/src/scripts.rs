// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

mod browser;
mod clipboard;
mod embeds;
mod player;

use faircamp_core::{Build, Catalog};

use crate::AssetHashes;

pub fn generate(asset_hashes: &mut AssetHashes, build: &mut Build, catalog: &Catalog) {
    browser::generate_browser_js(asset_hashes, build, catalog);
    clipboard::generate_clipboard_js(build);
    player::generate_player_js(asset_hashes, build);

    if build.embeds_requested {
        embeds::generate_embeds_js(asset_hashes, build);
    }
}

/// Escapes `'` as `\'` and `\` as `\\`
fn js_escape_inside_single_quoted_string(string: &str) -> String {
    string
        .replace('\\', "\\\\")
        .replace('\'', "\\'")
}
