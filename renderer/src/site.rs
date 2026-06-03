// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{ProcRelease, ProcSite};
use faircamp_util::hard_link_or_copy;

use crate::{Build, RenderError};
use crate::favicon;
use crate::scripts;
use crate::styles;
use crate::{
    render_artist,
    render_catalog,
    render_multitrack,
    render_track
};

pub fn render_site(
    build: &mut Build,
    site: &ProcSite,
) -> Result<(), RenderError> {
    // We always reserve the root index.html file. It might be rendered by an artist,
    // catalog, multitrack, or track, but it is always there.
    build.reserve_filename("index.html");

    // Rendering of the actual pages (html) depends on computed hashes for
    // dynamically generated assets (css, js) being available, hence we
    // immediately render these, making the asset hashes available for
    // consecutive steps.

    scripts::generate(build, site)?;
    styles::generate(build, site)?;

    // Favicon assets are entirely static, so could theoretically be written
    // elsewhere in the sequence as well
    if site.favicon {
        favicon::write(build)?;
    }

    // Render feeds, image, pages, etc. for artists
    for artist in &site.artists {
        render_artist(
            artist,
            build,
            site
        )?;
    }

    // Render catalog pages
    for catalog in &site.catalogs {
        render_catalog(
            build,
            catalog,
            site
        )?;
    }

    // Render pages for each multitrack (including playlists, track pages,
    // embeds, etc.) or track release
    for release in &site.releases {
        match release {
            ProcRelease::Multitrack(multitrack) => {
                render_multitrack(
                    build,
                    multitrack,
                    site
                )?;

                // Render pages for all public tracks
                for track in &multitrack.tracks {
                    render_track(
                        build,
                        Some(multitrack),
                        site,
                        track
                    )?;
                }

                // Render pages for all unlisted tracks
                for track in &multitrack.unlisted_tracks {
                    render_track(
                        build,
                        Some(multitrack),
                        site,
                        track
                    )?;
                }
            }
            ProcRelease::Track(track) => {
                render_track(
                    build,
                    None,
                    site,
                    track
                )?;
            }
        }
    }

    // Must be the last step because we need to check for collisions against
    // everything we wrote to the build directory ourselves beforehand.
    write_user_assets(build, site)?;

    // Report on all things that could (due to configuration/missing data) NOT
    // be generated (although the user might intuitively expect them to be).
    if site.base_url.is_none() {
        let mut not_generated = Vec::new();

        if site.embeds_requested() {
            not_generated.push("Embeds");
        }

        if site.platform_integration_requested() {
            not_generated.push("Platform integration tag metadata");
        }

        if site.feeds_requested() {
            not_generated.push("Feeds");
        }

        if site.m3u_requested() {
            not_generated.push("M3U playlists");
        }

        if !not_generated.is_empty() {
            let r_not_generated = not_generated.join(", ");
            let message = format!("No site.base_url specified, therefore the following could not be generated: {r_not_generated}");
            build.warning(message);
        }
    }

    Ok(())
}

// Writing user-provided extra site assets entails detecting collisions
// against all the directories/files we wrote ourselves already (which can
// only be done after we have written them, hence this should be called
// as the last build step).
fn write_user_assets(
    build: &mut Build,
    site: &ProcSite
) -> Result<(), RenderError> {
    let mut collisions = Vec::new();

    for site_asset in &site.site_assets {
        if build.reserve_filename(site_asset.filename.clone()) {
            let target_path = build.dir.join(&site_asset.filename);

            hard_link_or_copy(&site_asset.path, target_path)?;
        } else {
            collisions.push(site_asset.filename.clone());
        }
    }

    if !collisions.is_empty() {
        return Err(RenderError::UserAssetCollisions(collisions));
    }

    Ok(())
}
