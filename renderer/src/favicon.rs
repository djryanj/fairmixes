// SPDX-FileCopyrightText: 2023-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_util::ffs;

use crate::{AssetHashes, Build, RootPrefix};

const FAVICON_DARK_PNG: &[u8; 952] = include_bytes!("../../assets/favicon_dark.png");
const FAVICON_DARK_PNG_FILENAME: &str = "favicon_dark.png";

const FAVICON_LIGHT_PNG: &[u8; 945] = include_bytes!("../../assets/favicon_light.png");
const FAVICON_LIGHT_PNG_FILENAME: &str = "favicon_light.png";

#[cfg(not(target_os = "windows"))]
const FAVICON_SVG: &[u8; 1105] = include_bytes!("../../assets/favicon.svg");

#[cfg(target_os = "windows")]
const FAVICON_SVG: &[u8; 1109] = include_bytes!("../../assets/favicon.svg");

const FAVICON_SVG_FILENAME: &str = "favicon.svg";

pub fn header_tags(build: &Build, root_prefix: RootPrefix) -> String {
    let favicon_dark_png_hash = AssetHashes::FAVICON_DARK_PNG;
    let favicon_light_png_hash = AssetHashes::FAVICON_LIGHT_PNG;
    let favicon_svg_hash = AssetHashes::FAVICON_SVG;

    formatdoc!(r#"
        <link href="{root_prefix}{FAVICON_SVG_FILENAME}?{favicon_svg_hash}" rel="icon" type="image/svg+xml">
        <link href="{root_prefix}{FAVICON_LIGHT_PNG_FILENAME}?{favicon_light_png_hash}" rel="icon" type="image/png" media="(prefers-color-scheme: light)">
        <link href="{root_prefix}{FAVICON_DARK_PNG_FILENAME}?{favicon_dark_png_hash}" rel="icon" type="image/png"  media="(prefers-color-scheme: dark)">
    "#)
}

pub fn write(build: &mut Build) -> Result<(), ffs::Error> {
    ffs::write(
        build.dir.join(FAVICON_DARK_PNG_FILENAME),
        FAVICON_DARK_PNG
    )?;

    ffs::write(
        build.dir.join(FAVICON_LIGHT_PNG_FILENAME),
        FAVICON_LIGHT_PNG
    )?;

    ffs::write(
        build.dir.join(FAVICON_SVG_FILENAME),
        FAVICON_SVG
    )?;

    build.reserve_filename(FAVICON_DARK_PNG_FILENAME);
    build.reserve_filename(FAVICON_LIGHT_PNG_FILENAME);
    build.reserve_filename(FAVICON_SVG_FILENAME);

    Ok(())
}
