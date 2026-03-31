// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

fn main() {
    #[cfg(feature = "minify")]
    println!("cargo:rustc-env=FAIRCAMP_FEATURES=compiled with minified assets");
    #[cfg(not(feature = "minify"))]
    println!("cargo:rustc-env=FAIRCAMP_FEATURES=compiled without minified assets");
}
