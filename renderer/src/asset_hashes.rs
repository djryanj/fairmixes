// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

/// When we link to assets on the rendered pages, we append a unique asset
/// hash to each path (e.g. "player.js?g1VVfPoEjUw"), which is derived from
/// the file content of the asset. We do this in order to prompt browsers to
/// fetch new, uncached assets when their content has changed. This struct
/// groups together those hashes for all assets we use.
pub struct AssetHashes {
    pub browser_js: Option<String>,
    pub embeds_js: Option<String>,
    pub offline_js: Option<String>,
    pub player_js: Option<String>,
    pub site_css: Option<String>,
    pub theme_css: HashMap<String, String>,
    pub unlock_js: Option<String>
}

impl AssetHashes {
    pub const ADAPTIVE_THEME_CSS: &str = env!("FAIRCAMP_ADAPTIVE_THEME_CSS_HASH");
    pub const ADAPTIVE_THEME_JS: &str = env!("FAIRCAMP_ADAPTIVE_THEME_JS_HASH");
    pub const CLIPBOARD_JS: &str = env!("FAIRCAMP_CLIPBOARD_JS_HASH");
    pub const EMBEDS_CSS: &str = env!("FAIRCAMP_EMBEDS_CSS_HASH");
    pub const FAVICON_DARK_PNG: &str = env!("FAIRCAMP_FAVICON_DARK_PNG_HASH");
    pub const FAVICON_LIGHT_PNG: &str = env!("FAIRCAMP_FAVICON_LIGHT_PNG_HASH");
    pub const FAVICON_SVG: &str = env!("FAIRCAMP_FAVICON_SVG_HASH");

    pub fn new() -> AssetHashes {
        AssetHashes {
            browser_js: None,
            embeds_js: None,
            offline_js: None,
            player_js: None,
            site_css: None,
            theme_css: HashMap::default(),
            unlock_js: None
        }
    }
}
