// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::hash::Hash;
use std::path::Path;

use faircamp_core::{
    DownloadAccessBundle,
    ProcCatalog,
    ProcRelease,
    ProcTrack
};
use faircamp_util::{hard_link_or_copy, hash_with_salt};

use crate::{
    Build,
    RootPrefix,
    TrackPrefix
};
use crate::write_background_image;
use crate::paths::{
    cover_image_target_filename,
};
use crate::pages::{
    track_download_html,
    track_embed_codes_html,
    track_embed_html,
    track_html,
    track_purchase_html,
    track_unlock_html
};

pub fn render_track(
    build: &mut Build,
    catalog: &ProcCatalog,
    release: Option<&ProcRelease>,
    track: &ProcTrack
) {
    let track_permalink = &track.permalink;

    let track_dir = build.dir.join(track_permalink);

    build.reserve_filename(track_permalink.clone());

    // Write track dir
    fs::create_dir_all(&track_dir).unwrap();

    // Write track theme background image (dark)
    if let Some(dark) = &track.theme.dark {
        if let Some(asset) = &dark.background_image {
            write_background_image(
                asset,
                build
            );
        }
    }

    // Write track theme background image (light)
    if let Some(light) = &track.theme.light {
        if let Some(asset) = &light.background_image {
            write_background_image(
                asset,
                build
            );
        }
    }

    // Write track cover image
    if let Some(cover) = &track.cover {
        for asset in &cover.all_assets() {
            let target_filename = cover_image_target_filename(asset, &cover.content_hash);
            let target_path = track_dir.join(&target_filename);

            hard_link_or_copy(&asset.path, target_path);

            build.stats.add_image(asset.size);
        }
    }

    // Write track audio assets
    if let Some(track_audio) = &track.audio {
        for audio_asset in &track_audio.assets {
            let audio_format_dir = track_dir.join(&audio_asset.key);
            fs::create_dir_all(&audio_format_dir).unwrap();

            let asset_basename = &track.asset_basename;
            let extension = audio_asset.extension();
            let track_filename = format!("{asset_basename}{extension}");

            let hash = hash_with_salt(&catalog.url_salt, |hasher| {
                track_permalink.hash(hasher);
                audio_asset.key.hash(hasher);
                track_filename.hash(hasher);
            });

            let hash_dir = audio_format_dir.join(hash);

            fs::create_dir_all(&hash_dir).unwrap();

            hard_link_or_copy(&audio_asset.path, hash_dir.join(track_filename));

            build.stats.add_track(audio_asset.size);
        }
    }

    // Write track extras
    if track.extra_downloads {
        for extra in &track.extras {
            let hash = hash_with_salt(&catalog.url_salt, |hasher| {
                track_permalink.hash(hasher);
                "extras".hash(hasher);
                extra.sanitized_filename.hash(hasher);
            });

            let hash_dir = track_dir
                .join("extras")
                .join(hash);

            fs::create_dir_all(&hash_dir).unwrap();

            let target_path = hash_dir.join(&extra.sanitized_filename);

            hard_link_or_copy(&extra.path, target_path);

            build.stats.add_extra(extra.size);
        }
    }

    // Render track page

    let render = |
        index_dir: &Path,
        root_prefix: RootPrefix,
        track_prefix: TrackPrefix
    | {
        let track_html = track_html(
            build,
            catalog,
            release,
            root_prefix,
            track,
            track_prefix
        );

        fs::write(index_dir.join("index.html"), track_html).unwrap();
    };

    if track.index_page {
        let track_permalink = &track.permalink;
        let track_prefix = format!("{track_permalink}/");

        render(
            &build.dir,
            RootPrefix(""),
            TrackPrefix(&track_prefix)
        );
    } else {
        render(
            &track_dir,
            RootPrefix("../"),
            TrackPrefix("")
        );
    }

    // Render track embed pages
    if let Some(base_url) = &catalog.base_url {
        if track.embedding {
            // Render embed codes page (where people copy the iframe code)

            let embed_codes_dir = track_dir.join("embed_codes");

            fs::create_dir_all(&embed_codes_dir).unwrap();

            let embed_codes_html = track_embed_codes_html(
                base_url,
                build,
                catalog,
                release,
                track
            );


            fs::write(embed_codes_dir.join("index.html"), &embed_codes_html).unwrap();

            // Render embed page (which contains the actual embedded player)

            let track_embed_dir = track_dir.join("embed");

            fs::create_dir_all(&track_embed_dir).unwrap();

            let embed_html = track_embed_html(
                base_url,
                build,
                catalog,
                release,
                track
            );

            fs::write(track_embed_dir.join("index.html"), &embed_html).unwrap();
        }
    }

    // Render track download/purchase/unlock page
    if track.download_assets_available() {
        match &track.download_access {
            DownloadAccessBundle::Code { download_codes, unlock_info } => {
                let t_unlock_permalink = *build.locale.translations.unlock_permalink;

                let unlock_page_hash = hash_with_salt(&catalog.url_salt, |hasher| {
                    track.permalink.hash(hasher);
                    t_unlock_permalink.hash(hasher);
                });

                let unlock_page_dir = track_dir
                    .join(t_unlock_permalink)
                    .join(unlock_page_hash);

                fs::create_dir_all(&unlock_page_dir).unwrap();

                let unlock_html = track_unlock_html(
                    build,
                    catalog,
                    release,
                    track,
                    unlock_info
                );

                fs::write(unlock_page_dir.join("index.html"), &unlock_html).unwrap();

                let download_html = track_download_html(
                    build,
                    catalog,
                    release,
                    track
                );
                let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                let download_dir = track_dir.join(t_downloads_permalink);

                for code in download_codes {
                    let code_dir = download_dir.join(code);

                    fs::create_dir_all(&code_dir).unwrap();

                    fs::write(code_dir.join("index.html"), &download_html).unwrap();
                }
            }
            DownloadAccessBundle::Disabled => (),
            DownloadAccessBundle::External { .. } => (),
            DownloadAccessBundle::Free  => {
                let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                let download_page_hash = hash_with_salt(&catalog.url_salt, |hasher| {
                    track.permalink.hash(hasher);
                    t_downloads_permalink.hash(hasher);
                });

                let download_page_dir = track_dir
                    .join(t_downloads_permalink)
                    .join(download_page_hash);

                fs::create_dir_all(&download_page_dir).unwrap();

                let download_html = track_download_html(
                    build,
                    catalog,
                    release,
                    track
                );

                fs::write(download_page_dir.join("index.html"), &download_html).unwrap();
            }
            DownloadAccessBundle::Paycurtain { payment_info, price } => {
                if let Some(payment_info) = payment_info {
                    let t_purchase_permalink = *build.locale.translations.purchase_permalink;
                    let purchase_page_hash = hash_with_salt(&catalog.url_salt, |hasher| {
                        track.permalink.hash(hasher);
                        t_purchase_permalink.hash(hasher);
                    });

                    let purchase_page_dir = track_dir
                        .join(t_purchase_permalink)
                        .join(purchase_page_hash);

                    fs::create_dir_all(&purchase_page_dir).unwrap();

                    let purchase_html = track_purchase_html(
                        build,
                        catalog,
                        payment_info,
                        price,
                        release,
                        track
                    );

                    fs::write(purchase_page_dir.join("index.html"), &purchase_html).unwrap();

                    let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                    let download_page_hash = hash_with_salt(&catalog.url_salt, |hasher| {
                        track.permalink.hash(hasher);
                        t_downloads_permalink.hash(hasher);
                    });

                    let download_page_dir = track_dir
                        .join(t_downloads_permalink)
                        .join(download_page_hash);

                    fs::create_dir_all(&download_page_dir).unwrap();

                    let download_html = track_download_html(
                        build,
                        catalog,
                        release,
                        track
                    );

                    fs::write(download_page_dir.join("index.html"), &download_html).unwrap();
                } else {
                    let track_title = &track.title;
                    let message = format!("No payment info specified for track '{track_title}', no purchase/download option will be displayed for this track.");
                    build.warning(message);
                }
            }
        }
    }
}
