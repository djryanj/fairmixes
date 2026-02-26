// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint_build::{
    CompilerConfiguration,
    DefaultTranslationContext
};

fn main() {
    // Translations are located outside of the package directory, therefore we
    // explicitly instruct the build script to pick up changes in the source
    // directory for translations
    println!("cargo::rerun-if-changed=../translations/desktop");

    let config = CompilerConfiguration::new()
        .with_bundled_translations("../translations/desktop")
        .with_default_translation_context(DefaultTranslationContext::None);

    slint_build::compile_with_config("ui/main.slint", config).unwrap();
}
