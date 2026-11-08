// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;
use std::path::Path;

use faircamp_core::{
    DownloadAccessBundle,
    ProcMultitrack,
    ProcSite,
    ProcTrack
};
use faircamp_util::ffs;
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
    track_opengraph_metadata,
    track_purchase_html,
    track_unlock_html
};
use crate::redirect_html;

pub fn render_track(
    build: &mut Build,
    multitrack: Option<&ProcMultitrack>,
    site: &ProcSite,
    track: &ProcTrack
) -> Result<(), ffs::Error> {
    let track_permalink = &track.permalink;

    let track_dir = build.dir.join(track_permalink);

    build.reserve_filename(track_permalink.clone());

    // Write track dir
    ffs::create_dir_all(&track_dir)?;

    // Write track theme background image (dark)
    if let Some(dark) = &track.theme.dark {
        if let Some(asset) = &dark.background_image {
            write_background_image(
                asset,
                build
            )?;
        }
    }

    // Write track theme background image (light)
    if let Some(light) = &track.theme.light {
        if let Some(asset) = &light.background_image {
            write_background_image(
                asset,
                build
            )?;
        }
    }

    // Write track cover image
    if let Some(cover) = &track.cover {
        for asset in &cover.all_assets() {
            let target_filename = cover_image_target_filename(asset, &cover.content_hash);
            let target_path = track_dir.join(&target_filename);

            hard_link_or_copy(&asset.path, target_path)?;

            build.stats.add_image(asset.size);
        }
    }

    // Write track audio assets
    if let Some(track_audio) = &track.audio {
        for audio_asset in &track_audio.assets {
            let audio_format_dir = track_dir.join(&audio_asset.key);
            ffs::create_dir_all(&audio_format_dir)?;

            let asset_basename = &track.asset_basename;
            let extension = audio_asset.extension();
            let track_filename = format!("{asset_basename}.{extension}");

            let hash = hash_with_salt(&site.url_salt, |hasher| {
                track_permalink.hash(hasher);
                audio_asset.key.hash(hasher);
                track_filename.hash(hasher);
            });

            let hash_dir = audio_format_dir.join(hash);

            ffs::create_dir_all(&hash_dir)?;

            hard_link_or_copy(&audio_asset.path, hash_dir.join(track_filename))?;

            build.stats.add_track(audio_asset.size);
        }
    }

    // Write track extras
    if track.extra_downloads.separate() {
        for extra in &track.extras {
            let hash = hash_with_salt(&site.url_salt, |hasher| {
                track_permalink.hash(hasher);
                "extras".hash(hasher);
                extra.sanitized_filename.hash(hasher);
            });

            let hash_dir = track_dir
                .join("extras")
                .join(hash);

            ffs::create_dir_all(&hash_dir)?;

            let target_path = hash_dir.join(&extra.sanitized_filename);

            hard_link_or_copy(&extra.path, target_path)?;

            build.stats.add_extra(extra.size);
        }
    }

    // Render track page
    if let Some(url) = &track.external_page {
        // Redirect permalink to external page

        let html = redirect_html(
            build,
            None,
            site,
            url
        );

        ffs::write(track_dir.join("index.html"), html)?;
    } else {
        let render_local_page = |
            index_dir: &Path,
            root_prefix: RootPrefix,
            track_prefix: TrackPrefix
        | {
            let track_html = track_html(
                build,
                multitrack,
                root_prefix,
                site,
                track,
                track_prefix
            );

            ffs::write(index_dir.join("index.html"), track_html)
        };

        if track.homepage {
            // Render page as homepage

            let track_permalink = &track.permalink;
            let track_prefix = format!("{track_permalink}/");

            render_local_page(
                &build.dir,
                RootPrefix::new(""),
                TrackPrefix::new(&track_prefix)
            )?;

            // Redirect permalink to homepage

            let opengraph_meta = if track.platform_integration.enabled() &&
                let Some(base_url) = &site.base_url
            {
                let opengraph_meta = track_opengraph_metadata(
                    base_url,
                    multitrack,
                    site,
                    track
                );

                Some(opengraph_meta)
            } else {
                None
            };

            let html = redirect_html(
                build,
                opengraph_meta,
                site,
                "../"
            );

            ffs::write(track_dir.join("index.html"), html)?;
        } else {
            // Render page under permalink

            render_local_page(
                &track_dir,
                RootPrefix::new("../"),
                TrackPrefix::new("")
            )?;
        }
    }

    // Render track embed pages
    if let Some(base_url) = &site.base_url && track.embedding {
        // Render embed codes page (where people copy the iframe code)

        // If there is no streamable audio we do not render the embed codes
        // page. We do however always render the embed itself because someone
        // might have embedded the track before its audio became
        // unstreamable. For this we display a notice about the track not
        // being available for streaming in the embed.
        if track.streamable() {
            let embed_codes_dir = track_dir.join("embed_codes");

            ffs::create_dir_all(&embed_codes_dir)?;

            let embed_codes_html = track_embed_codes_html(
                base_url,
                build,
                multitrack,
                site,
                track
            );


            ffs::write(embed_codes_dir.join("index.html"), &embed_codes_html)?;
        }

        // Render embed page (which contains the actual embedded player)

        let track_embed_dir = track_dir.join("embed");

        ffs::create_dir_all(&track_embed_dir)?;

        let embed_html = track_embed_html(
            base_url,
            build,
            site,
            track
        );

        ffs::write(track_embed_dir.join("index.html"), &embed_html)?;
    }

    // Render track download/purchase/unlock page
    if track.download_assets_available() {
        match &track.download_access {
            DownloadAccessBundle::Code { download_codes, unlock_info } => {
                let t_unlock_permalink = *build.locale.translations.unlock_permalink;

                let unlock_page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    track.permalink.hash(hasher);
                    t_unlock_permalink.hash(hasher);
                });

                let unlock_page_dir = track_dir
                    .join(t_unlock_permalink)
                    .join(unlock_page_hash);

                ffs::create_dir_all(&unlock_page_dir)?;

                let unlock_html = track_unlock_html(
                    build,
                    multitrack,
                    site,
                    track,
                    unlock_info
                );

                ffs::write(unlock_page_dir.join("index.html"), &unlock_html)?;

                let download_html = track_download_html(
                    build,
                    multitrack,
                    site,
                    track
                );
                let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                let download_dir = track_dir.join(t_downloads_permalink);

                for code in download_codes {
                    let code_dir = download_dir.join(code);

                    ffs::create_dir_all(&code_dir)?;

                    ffs::write(code_dir.join("index.html"), &download_html)?;
                }
            }
            DownloadAccessBundle::Disabled => (),
            DownloadAccessBundle::External { .. } => (),
            DownloadAccessBundle::Free  => {
                let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                let download_page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    track.permalink.hash(hasher);
                    t_downloads_permalink.hash(hasher);
                });

                let download_page_dir = track_dir
                    .join(t_downloads_permalink)
                    .join(download_page_hash);

                ffs::create_dir_all(&download_page_dir)?;

                let download_html = track_download_html(
                    build,
                    multitrack,
                    site,
                    track
                );

                ffs::write(download_page_dir.join("index.html"), &download_html)?;
            }
            DownloadAccessBundle::Paycurtain { payment_info, price } => {
                let t_purchase_permalink = *build.locale.translations.purchase_permalink;
                let purchase_page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    track.permalink.hash(hasher);
                    t_purchase_permalink.hash(hasher);
                });

                let purchase_page_dir = track_dir
                    .join(t_purchase_permalink)
                    .join(purchase_page_hash);

                ffs::create_dir_all(&purchase_page_dir)?;

                let purchase_html = track_purchase_html(
                    build,
                    payment_info.as_deref(),
                    price,
                    multitrack,
                    site,
                    track
                );

                ffs::write(purchase_page_dir.join("index.html"), &purchase_html)?;

                let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                let download_page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    track.permalink.hash(hasher);
                    t_downloads_permalink.hash(hasher);
                });

                let download_page_dir = track_dir
                    .join(t_downloads_permalink)
                    .join(download_page_hash);

                ffs::create_dir_all(&download_page_dir)?;

                let download_html = track_download_html(
                    build,
                    multitrack,
                    site,
                    track
                );

                ffs::write(download_page_dir.join("index.html"), &download_html)?;
            }
        }
    }

    Ok(())
}
