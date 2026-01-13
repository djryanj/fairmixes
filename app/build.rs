// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

fn main() {
    #[cfg(all(feature = "libvips", feature = "minify"))]
    println!("cargo:rustc-env=FAIRCAMP_FEATURES=compiled with libvips and minified assets");
    #[cfg(all(feature = "libvips", not(feature = "minify")))]
    println!("cargo:rustc-env=FAIRCAMP_FEATURES=compiled with libvips, without minified assets");
    #[cfg(all(not(feature = "libvips"), feature = "minify"))]
    println!("cargo:rustc-env=FAIRCAMP_FEATURES=compiled without libvips, with minified assets");
    #[cfg(all(not(feature = "libvips"), not(feature = "minify")))]
    println!("cargo:rustc-env=FAIRCAMP_FEATURES=compiled without libvips or minified assets");
}
