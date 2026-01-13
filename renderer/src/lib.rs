// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::hash::Hash;
use std::path::Path;

use indoc::formatdoc;

use faircamp_core::{
    Build,
    Catalog,
    DownloadAccess,
    Release
};
use faircamp_core::TRACK_NUMBERS;

mod asset_hashes;
mod embed_layout;
mod favicon;
mod feeds;
mod icons;
mod layout;
mod m3u;
mod opengraph;
mod pages;
mod scripts;
mod styles;
mod widgets;

use asset_hashes::AssetHashes;
use embed_layout::EmbedLayout;
use layout::Layout;
use m3u::M3U_PLAYLIST_FILENAME;
use opengraph::OpenGraphMeta;
use pages::{
    artist_html,
    image_descriptions_html,
    index_html,
    release_html,
    release_unlock_html,
    release_download_html,
    release_purchase_html,
    release_embed_codes_html,
    release_embed_html,
    subscribe_html,
    track_embed_codes_html,
    track_embed_html,
    track_html,
    track_unlock_html,
    track_download_html,
    track_purchase_html
};
use widgets::Truncation;

fn ensure_dir_all_and_write_index(dir: &Path, html: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("index.html"), html).unwrap();
}

/// Takes `seconds` and adaptively formats them as `M:SS`, or `H:MM:SS` if
/// longer than one hour.
pub fn format_duration(seconds: f32) -> String {
    const SECONDS_HOUR: u32 = 60 * 60;

    let seconds_u32 = seconds as u32;

    if seconds_u32 > SECONDS_HOUR {
        let hour = seconds_u32 / SECONDS_HOUR;
        let minute = (seconds_u32 % SECONDS_HOUR) / 60;
        let second = seconds_u32 % 60;
        format!("{hour}:{minute:02}:{second:02}")
    } else {
        let minute = seconds_u32 / 60;
        let second = seconds_u32 % 60;
        format!("{minute}:{second:02}")
    }
}

pub fn render(build: &mut Build, catalog: &Catalog) -> Result<(), String> {
    let mut asset_hashes = AssetHashes::new();

    // Rendering of the actual pages (html) depends on asset hashes
    // (for css/favicon/js assets) being available, hence these are the
    // second thing we compute.
    favicon::write(&mut asset_hashes, build, &catalog.favicon);
    scripts::generate(&mut asset_hashes, build, &catalog);
    styles::generate(&mut asset_hashes, build, &catalog);

    if build.base_url.is_some() {
        // Render M3U playlist
        if catalog.m3u {
            let r_m3u = m3u::generate_for_catalog(&build, &catalog);
            fs::write(build.build_dir.join(M3U_PLAYLIST_FILENAME), r_m3u).unwrap();
            build.reserve_filename(M3U_PLAYLIST_FILENAME);
        }

        if catalog.feeds.any_requested() {
            // Render feed (xml) files (Atom, Generic RSS, Media RSS, Podcast RSS, as enabled)
            feeds::generate(build, &catalog);

            // Render subscription choices page
            let subscribe_permalink = catalog.subscribe_permalink.as_ref().unwrap();
            let subscribe_dir = build.build_dir.join(subscribe_permalink);
            fs::create_dir_all(&subscribe_dir).unwrap();
            let subscribe_html = subscribe_html(
                &asset_hashes,
                &build,
                &catalog
            );
            fs::write(subscribe_dir.join("index.html"), subscribe_html).unwrap();
            build.reserve_filename(subscribe_permalink);
        }
    }

    // Render homepage (page for all releases)
    let index_html = index_html(
        &asset_hashes,
        &build,
        &catalog
    );
    fs::write(build.build_dir.join("index.html"), index_html).unwrap();
    build.reserve_filename("index.html");

    // Render pages for each release (including playlists, track pages, embeds, etc.)
    for release in &catalog.releases {
        let release_mut = release.borrow_mut();
        write_release_pages_and_playlist_files(
            &asset_hashes,
            build,
            &catalog,
            &release_mut
        );
        build.reserve_filename(release_mut.permalink.slug.clone());
    }

    // Render pages for featured artists (these are populated only in label mode)
    for artist in &catalog.featured_artists {
        let artist_ref = artist.borrow();
        let artist_dir = build.build_dir.join(&artist_ref.permalink.slug);

        fs::create_dir_all(&artist_dir).unwrap();

        // Render m3u playlist
        if let Some(base_url) = &build.base_url {
            if artist_ref.m3u {
                let r_m3u = m3u::generate_for_artist(&artist_ref, base_url, &build);
                fs::write(artist_dir.join(M3U_PLAYLIST_FILENAME), r_m3u).unwrap();
            }
        }

        let artist_html = artist_html(
            &artist_ref,
            &asset_hashes,
            &build,
            &catalog
        );
        fs::write(artist_dir.join("index.html"), artist_html).unwrap();
        build.reserve_filename(artist_ref.permalink.slug.clone());
    }

    // Render image descriptions page (when needed)
    if build.missing_image_descriptions {
        let t_image_descriptions_permalink = *build.locale.translations.image_descriptions_permalink;
        let image_descriptions_dir = build.build_dir.join(t_image_descriptions_permalink);
        let image_descriptions_html = image_descriptions_html(
            &asset_hashes,
            &build,
            &catalog
        );
        fs::create_dir(&image_descriptions_dir).unwrap();
        fs::write(image_descriptions_dir.join("index.html"), image_descriptions_html).unwrap();
        build.reserve_filename(t_image_descriptions_permalink);
    }

    // Must be the last step because we need to check for collisions against
    // everything we wrote to the build directory ourselves beforehand.
    if let Err(collisions) = catalog.write_user_assets(build) {
        let collisions_joined = collisions
            .iter()
            .map(|filename| format!("'{filename}'"))
            .collect::<Vec<String>>()
            .join(", ");

        let message = formatdoc!(r#"
            One or more filenames of your custom site assets collide with filenames already used by faircamp itself: {collisions_joined}
            Please rename the respective site assets, making sure to update all references pointing to it (both in site_metadata and in your own files, if applies).
        "#);

        return Err(message);
    }

    if build.base_url.is_none() {
        let mut not_generated = Vec::new();

        if build.embeds_requested { not_generated.push("Embeds"); }
        if catalog.opengraph { not_generated.push("Open Graph meta tags"); }
        if catalog.feeds.any_requested() { not_generated.push("Feeds"); }
        if catalog.m3u ||
            catalog.artists.iter().any(|artist| artist.borrow().m3u) ||
            catalog.releases.iter().any(|release| release.borrow().m3u) {
            not_generated.push("M3U playlists");
        }

        if !not_generated.is_empty() {
            let r_not_generated = not_generated.join(", ");
            let message = format!("No catalog.base_url specified, therefore the following could not be generated: {r_not_generated}");
            build.warning(message);
        }
    }

    Ok(())
}

pub fn write_release_pages_and_playlist_files(
    asset_hashes: &AssetHashes,
    build: &mut Build,
    catalog: &Catalog,
    release: &Release
) {
    // Render release page
    let release_dir = build.build_dir.join(&release.permalink.slug);
    let release_html = release_html(
        asset_hashes,
        build,
        catalog,
        release
    );
    ensure_dir_all_and_write_index(&release_dir, &release_html);

    // Render release download/purchase/unlock page
    if !release.download_formats.is_empty() ||
       ((release.extra_downloads.bundled || release.extra_downloads.separate) && !release.extras.is_empty()) {
        match &release.download_access {
            DownloadAccess::Code { download_codes, unlock_info } => {
                let t_unlock_permalink = *build.locale.translations.unlock_permalink;
                let unlock_page_hash = build.hash_with_salt(|hasher| {
                    release.permalink.slug.hash(hasher);
                    t_unlock_permalink.hash(hasher);
                });

                let unlock_page_dir = build.build_dir
                    .join(&release.permalink.slug)
                    .join(t_unlock_permalink)
                    .join(unlock_page_hash);

                let unlock_html = release_unlock_html(
                    asset_hashes,
                    build,
                    catalog,
                    release,
                    unlock_info
                );
                ensure_dir_all_and_write_index(&unlock_page_dir, &unlock_html);

                let download_html = release_download_html(
                    asset_hashes,
                    build,
                    catalog,
                    release
                );
                let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                let download_dir = build.build_dir
                    .join(&release.permalink.slug)
                    .join(t_downloads_permalink);

                for code in download_codes {
                    let code_dir = download_dir.join(code);
                    ensure_dir_all_and_write_index(&code_dir, &download_html);
                }
            }
            DownloadAccess::Disabled => (),
            DownloadAccess::External { .. } => (),
            DownloadAccess::Free  => {
                let download_html = release_download_html(
                    asset_hashes,
                    build,
                    catalog,
                    release
                );
                let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                let download_page_hash = build.hash_with_salt(|hasher| {
                    release.permalink.slug.hash(hasher);
                    t_downloads_permalink.hash(hasher);
                });

                let download_page_dir = build.build_dir
                    .join(&release.permalink.slug)
                    .join(t_downloads_permalink)
                    .join(download_page_hash);

                ensure_dir_all_and_write_index(&download_page_dir, &download_html);
            }
            DownloadAccess::Paycurtain { payment_info, price } => {
                if let Some(payment_info) = payment_info {
                    let t_purchase_permalink = *build.locale.translations.purchase_permalink;
                    let purchase_page_hash = build.hash_with_salt(|hasher| {
                        release.permalink.slug.hash(hasher);
                        t_purchase_permalink.hash(hasher);
                    });

                    let purchase_page_dir = build.build_dir
                        .join(&release.permalink.slug)
                        .join(t_purchase_permalink)
                        .join(purchase_page_hash);

                    let purchase_html = release_purchase_html(
                        asset_hashes,
                        build,
                        catalog,
                        payment_info,
                        price,
                        release
                    );
                    ensure_dir_all_and_write_index(&purchase_page_dir, &purchase_html);

                    let download_html = release_download_html(
                        asset_hashes,
                        build,
                        catalog,
                        release
                    );
                    let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                    let download_page_hash = build.hash_with_salt(|hasher| {
                        release.permalink.slug.hash(hasher);
                        t_downloads_permalink.hash(hasher);
                    });

                    let download_page_dir = build.build_dir
                        .join(&release.permalink.slug)
                        .join(t_downloads_permalink)
                        .join(download_page_hash);

                    ensure_dir_all_and_write_index(&download_page_dir, &download_html);
                } else {
                    let release_title = &release.title;
                    let message = format!("No payment info specified for release '{release_title}', no purchase/download option will be displayed for this release.");
                    build.warning(message);
                }
            }
        }
    }

    if let Some(base_url) = &build.base_url {
        // Render m3u playlist
        if release.m3u {
            let r_m3u = m3u::generate_for_release(base_url, build, release);
            fs::write(release_dir.join(M3U_PLAYLIST_FILENAME), r_m3u).unwrap();
        }

        // Render release embed pages
        if release.embedding {
            let release_embed_codes_dir = release_dir.join("embed");
            let release_embed_codes_html = release_embed_codes_html(
                asset_hashes,
                base_url,
                build,
                catalog,
                release
            );
            ensure_dir_all_and_write_index(&release_embed_codes_dir, &release_embed_codes_html);

            if release.embedding {
                let release_embed_dir = release_embed_codes_dir.join("all");
                let release_embed_html = release_embed_html(
                    asset_hashes,
                    base_url,
                    build,
                    catalog,
                    release);
                ensure_dir_all_and_write_index(&release_embed_dir, &release_embed_html);
            }
        }

        // Render track embed pages
        for (track, track_number) in release.tracks.iter().zip(TRACK_NUMBERS) {
            if track.embedding {
                let track_embed_codes_dir = release_dir.join(track_number.to_string()).join("embed");
                let track_embed_codes_html = track_embed_codes_html(
                    asset_hashes,
                    base_url,
                    build,
                    catalog,
                    release, track,
                    track_number
                );
                ensure_dir_all_and_write_index(&track_embed_codes_dir, &track_embed_codes_html);

                let track_embed_dir = release_dir.join("embed").join(track_number.to_string());
                let track_embed_html = track_embed_html(
                    asset_hashes,
                    base_url,
                    build,
                    release,
                    track,
                    track_number
                );
                ensure_dir_all_and_write_index(&track_embed_dir, &track_embed_html);
            }
        }
    }

    // Render pages for each track
    for (track, track_number) in release.tracks.iter().zip(TRACK_NUMBERS) {
        // Render track page
        let track_dir = release_dir.join(track_number.to_string());
        let track_html = track_html(
            asset_hashes,
            build,
            catalog,
            release,
            track,
            track_number
        );
        ensure_dir_all_and_write_index(&track_dir, &track_html);

        // Render track download/purchase/unlock page
        if !track.download_formats.is_empty() ||
           (track.extra_downloads && !track.extras.is_empty()) {
            match &track.download_access {
                DownloadAccess::Code { download_codes, unlock_info } => {
                    let t_unlock_permalink = *build.locale.translations.unlock_permalink;

                    let unlock_page_hash = build.hash_with_salt(|hasher| {
                        release.permalink.slug.hash(hasher);
                        track_number.hash(hasher);
                        t_unlock_permalink.hash(hasher);
                    });

                    let unlock_page_dir = build.build_dir
                        .join(&release.permalink.slug)
                        .join(track_number.to_string())
                        .join(t_unlock_permalink)
                        .join(unlock_page_hash);

                    let unlock_html = track_unlock_html(
                        asset_hashes,
                        build,
                        catalog,
                        release,
                        track,
                        track_number,
                        unlock_info
                    );
                    ensure_dir_all_and_write_index(&unlock_page_dir, &unlock_html);

                    let download_html = track_download_html(
                        asset_hashes,
                        build,
                        catalog,
                        release,
                        track,
                        track_number
                    );
                    let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                    let download_dir = build.build_dir
                        .join(&release.permalink.slug)
                        .join(track_number.to_string())
                        .join(t_downloads_permalink);

                    for code in download_codes {
                        let code_dir = download_dir.join(code);
                        ensure_dir_all_and_write_index(&code_dir, &download_html);
                    }
                }
                DownloadAccess::Disabled => (),
                DownloadAccess::External { .. } => (),
                DownloadAccess::Free  => {
                    let download_html = track_download_html(
                        asset_hashes,
                        build,
                        catalog,
                        release,
                        track,
                        track_number
                    );
                    let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                    let download_page_hash = build.hash_with_salt(|hasher| {
                        release.permalink.slug.hash(hasher);
                        track_number.hash(hasher);
                        t_downloads_permalink.hash(hasher);
                    });

                    let download_page_dir = build.build_dir
                        .join(&release.permalink.slug)
                        .join(track_number.to_string())
                        .join(t_downloads_permalink)
                        .join(download_page_hash);

                    ensure_dir_all_and_write_index(&download_page_dir, &download_html);
                }
                DownloadAccess::Paycurtain { payment_info, price } => {
                    if let Some(payment_info) = payment_info {
                        let t_purchase_permalink = *build.locale.translations.purchase_permalink;
                        let purchase_page_hash = build.hash_with_salt(|hasher| {
                            release.permalink.slug.hash(hasher);
                            track_number.hash(hasher);
                            t_purchase_permalink.hash(hasher);
                        });

                        let purchase_page_dir = build.build_dir
                            .join(&release.permalink.slug)
                            .join(track_number.to_string())
                            .join(t_purchase_permalink)
                            .join(purchase_page_hash);

                        let purchase_html = track_purchase_html(
                            asset_hashes,
                            build,
                            catalog,
                            payment_info,
                            price,
                            release,
                            track,
                            track_number
                        );
                        ensure_dir_all_and_write_index(&purchase_page_dir, &purchase_html);

                        let download_html = track_download_html(
                            asset_hashes,
                            build,
                            catalog,
                            release,
                            track,
                            track_number
                        );
                        let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                        let download_page_hash = build.hash_with_salt(|hasher| {
                            release.permalink.slug.hash(hasher);
                            track_number.hash(hasher);
                            t_downloads_permalink.hash(hasher);
                        });

                        let download_page_dir = build.build_dir
                            .join(&release.permalink.slug)
                            .join(track_number.to_string())
                            .join(t_downloads_permalink)
                            .join(download_page_hash);

                        ensure_dir_all_and_write_index(&download_page_dir, &download_html);
                    } else {
                        let release_title = &release.title;
                        let message = format!("No payment info specified for track '{release_title}', no purchase/download option will be displayed for this track.");
                        build.warning(message);
                    }
                }
            }
        }
    }
}
