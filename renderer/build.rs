// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

fn main() {
    preprocess_assets();
}

fn precompute_hash(content: &[u8], hash_varname: &str) {
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    let hash = hasher.finish();
    let hash_encoded = URL_SAFE_NO_PAD.encode(hash.to_le_bytes());
    println!("cargo:rustc-env={hash_varname}={hash_encoded}");
}

fn preprocess_assets() {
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

    preprocess_css(
        "adaptive_theme.css",
        Some("FAIRCAMP_ADAPTIVE_THEME_CSS_HASH"),
        include_str!("assets/adaptive_theme.css"),
        "FAIRCAMP_ADAPTIVE_THEME_CSS"
    );

    preprocess_css(
        "embeds.css",
        Some("FAIRCAMP_EMBEDS_CSS_HASH"),
        include_str!("assets/embeds.css"),
        "FAIRCAMP_EMBEDS_CSS"
    );

    preprocess_css(
        "site.css",
        None,
        include_str!("assets/site.css"),
        "FAIRCAMP_SITE_CSS"
    );

    preprocess_css(
        "theming_widget.css",
        None,
        include_str!("assets/theming_widget.css"),
        "FAIRCAMP_THEMING_WIDGET_CSS"
    );

    preprocess_js(
        "adaptive_theme.js",
        Some("FAIRCAMP_ADAPTIVE_THEME_JS_HASH"),
        include_str!("assets/adaptive_theme.js"),
        "FAIRCAMP_ADAPTIVE_THEME_JS"
    );

    preprocess_js(
        "browser.js",
        None,
        include_str!("assets/browser.js"),
        "FAIRCAMP_BROWSER_JS"
    );

    preprocess_js(
        "clipboard.js",
        Some("FAIRCAMP_CLIPBOARD_JS_HASH"),
        include_str!("assets/clipboard.js"),
        "FAIRCAMP_CLIPBOARD_JS"
    );

    preprocess_js(
        "embeds.js",
        None,
        include_str!("assets/embeds.js"),
        "FAIRCAMP_EMBEDS_JS"
    );

    preprocess_js(
        "offline.js",
        None,
        include_str!("assets/offline.js"),
        "FAIRCAMP_OFFLINE_JS"
    );

    preprocess_js(
        "sw.js",
        None,
        include_str!("assets/sw.js"),
        "FAIRCAMP_SW_JS"
    );

    preprocess_js(
        "player.js",
        None,
        include_str!("assets/player.js"),
        "FAIRCAMP_PLAYER_JS"
    );

    preprocess_js(
        "unlock.js",
        None,
        include_str!("assets/unlock.js"),
        "FAIRCAMP_UNLOCK_JS"
    );
}

fn preprocess_css(
    filename: &str,
    hash_varname: Option<&str>,
    input: &str,
    varname: &str
) {
    let target_path = Path::new(&env::var("OUT_DIR").unwrap())
        .join(filename)
        .to_str()
        .unwrap()
        .to_string();

    #[cfg(not(feature = "minify"))]
    let output = input;

    #[cfg(feature = "minify")]
    let output = minify_css::minify(input);

    fs::write(&target_path, &output).unwrap();

    println!("cargo:rustc-env={varname}={target_path}");

    if let Some(hash_varname) = hash_varname {
        precompute_hash(output.as_bytes(), hash_varname);
    }
}

fn preprocess_js(
    filename: &str,
    hash_varname: Option<&str>,
    input: &str,
    varname: &str
) {
    let target_path = Path::new(&env::var("OUT_DIR").unwrap())
        .join(filename)
        .to_str()
        .unwrap()
        .to_string();

    #[cfg(not(feature = "minify"))]
    let output = input;

    #[cfg(feature = "minify")]
    let output = minify_js::minify(input);

    fs::write(&target_path, &output).unwrap();

    println!("cargo:rustc-env={varname}={target_path}");

    if let Some(hash_varname) = hash_varname {
        precompute_hash(output.as_bytes(), hash_varname);
    }
}

#[cfg(feature = "minify")]
mod minify_css {
    use lightningcss::stylesheet::{StyleSheet, ParserOptions, MinifyOptions, PrinterOptions};

    pub fn minify(input: &str) -> String {
        let mut stylesheet = StyleSheet::parse(input, ParserOptions::default()).unwrap();

        stylesheet.minify(MinifyOptions::default()).unwrap();

        let printer_options = PrinterOptions {
            minify: true,
            ..PrinterOptions::default()
        };

        stylesheet
            .to_css(printer_options)
            .unwrap()
            .code
    }
}

#[cfg(feature = "minify")]
mod minify_js {
    const SOURCE_TYPE: SourceType = SourceType::cjs();

    use oxc_allocator::Allocator;
    use oxc_codegen::{Codegen, CodegenOptions};
    use oxc_compat::EngineTargets;
    use oxc_mangler::MangleOptions;
    use oxc_minifier::{CompressOptions, Minifier, MinifierOptions};
    use oxc_parser::Parser;
    use oxc_span::SourceType;

    pub fn minify(input: &str) -> String {
        let mut allocator = Allocator::default();

        let first_pass_result = minify_pass(&allocator, input);

        allocator.reset();

        minify_pass(&allocator, &first_pass_result)
    }

    fn minify_pass(allocator: &Allocator, input: &str) -> String {
        let parser_return = Parser::new(allocator, input, SOURCE_TYPE)
            .parse();

        let mut program = parser_return.program;

        let compress_options = CompressOptions {
            target: EngineTargets::from_target("es2020").unwrap(),
            ..CompressOptions::default()
        };

        let minifier_options = MinifierOptions {
            mangle: Some(MangleOptions::default()),
            compress: Some(compress_options),
        };

        let minifier_return = Minifier::new(minifier_options)
            .minify(allocator, &mut program);

        let codegen_options = CodegenOptions {
            minify: true,
            ..CodegenOptions::default()
        };

        Codegen::new()
            .with_options(codegen_options)
            .with_scoping(minifier_return.scoping)
            .build(&program)
            .code
    }
}
