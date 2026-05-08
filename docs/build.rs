// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::{DefaultHasher, Hash, Hasher};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

fn main() {
    precompute_hash(
        include_bytes!("assets/clipboard.js"),
        "FAIRCAMP_CLIPBOARD_JS_HASH"
    );

    precompute_hash(
        include_bytes!("assets/docs.css"),
        "FAIRCAMP_DOCS_CSS_HASH"
    );

    precompute_hash(
        include_bytes!("../assets/favicon_dark.png"),
        "FAIRCAMP_FAVICON_DARK_PNG_HASH"
    );

    precompute_hash(
        include_bytes!("../assets/favicon_light.png"),
        "FAIRCAMP_FAVICON_LIGHT_PNG_HASH"
    );

    precompute_hash(
        include_bytes!("../assets/favicon.svg"),
        "FAIRCAMP_FAVICON_SVG_HASH"
    );
}

fn precompute_hash(content: &[u8], hash_varname: &str) {
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    let hash = hasher.finish();
    let hash_encoded = URL_SAFE_NO_PAD.encode(hash.to_le_bytes());
    println!("cargo:rustc-env={hash_varname}={hash_encoded}");
}
