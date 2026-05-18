// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{ProcRelease, ProcSite};
use faircamp_util::ffs;

use crate::Build;

mod adaptive_theme_styles;
mod embeds_styles;
mod site_styles;
mod theme_styles;

use adaptive_theme_styles::write_adaptive_theme_css;
use embeds_styles::write_embeds_css;
use site_styles::generate_site_css;
use theme_styles::generate_theme_css;

pub fn generate(
    build: &mut Build,
    site: &ProcSite
) -> Result<(), ffs::Error> {
    generate_site_css(build)?;

    if site.adaptive_theme_requested() {
        write_adaptive_theme_css(build)?;
    }

    if site.embeds_requested() {
        write_embeds_css(build)?;
    }

    for artist in &site.artists {
        // TODO: Should this condition be `artist.local_page && !artist.external_page` ?
        // (If so potentially implement this by merging local_page and external_page into
        // a single `page: Page::Internal|External(url)` property?)
        if artist.local_page {
            generate_theme_css(
                build,
                &artist.theme
            )?;
        }
    }

    for catalog in &site.catalogs {
        generate_theme_css(build, &catalog.theme)?;
    }

    for release in &site.releases {
        match release {
            ProcRelease::Multitrack(multitrack) => {
                generate_theme_css(
                    build,
                    &multitrack.theme
                )?;

                for track in &multitrack.tracks {
                    generate_theme_css(
                        build,
                        &track.theme
                    )?;
                }
            }
            ProcRelease::Track(track) => {
                generate_theme_css(
                    build,
                    &track.theme
                )?;
            }
        }
    }

    Ok(())
}
