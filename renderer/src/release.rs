// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::hash::Hash;
use std::path::Path;

use faircamp_core::{
    DownloadAccessBundle,
    PodcastCategory,
    ProcAudioFormat,
    ProcCatalog,
    ProcRelease,
    SiteUrl
};
use faircamp_util::{hard_link_or_copy, hash_with_salt};

use crate::{
    Build,
    Prefix,
    ReleasePrefix,
    RootPrefix
};
use crate::M3U_PLAYLIST_FILENAME;
use crate::feeds::{
    AtomAuthor,
    AtomEntry,
    AtomEntrySummary,
    AtomFeed,
    RssChannel,
    RssDescription,
    RssItem,
    RssItemAudio
};
use crate::feeds::atom;
use crate::feeds::rss;
use crate::m3u;
use crate::paths::{
    cover_image_target_filename,
    feed_image_target_filename,
    file_url,
    page_index_url
};
use crate::pages::{
    release_html,
    release_embed_codes_html,
    release_embed_html,
    release_download_html,
    release_purchase_html,
    release_unlock_html,
    subscribe_html
};
use crate::write_background_image;

pub fn render_release(
    build: &mut Build,
    catalog: &ProcCatalog,
    release: &ProcRelease
) {
    let release_dir = build.dir.join(&release.permalink);

    build.reserve_filename(release.permalink.clone());

    // Write release dir
    fs::create_dir_all(&release_dir).unwrap();

    // Write release theme background image (dark)
    if let Some(dark) = &release.theme.dark {
        if let Some(asset) = &dark.background_image {
            write_background_image(
                asset,
                build
            );
        }
    }

    // Write release theme background image (light)
    if let Some(light) = &release.theme.light {
        if let Some(asset) = &light.background_image {
            write_background_image(
                asset,
                build
            );
        }
    }

    // Write release cover image
    if let Some(cover) = &release.cover {
        for asset in &cover.all_assets() {
            let target_filename = cover_image_target_filename(asset, &cover.content_hash);
            let target_path = release_dir.join(&target_filename);

            hard_link_or_copy(&asset.path, target_path);

            build.stats.add_image(asset.size);
        }
    }

    // Render release page

    let render = |
        index_dir: &Path,
        release_prefix: ReleasePrefix,
        root_prefix: RootPrefix
    | {
        let release_html = release_html(
            build,
            catalog,
            release,
            release_prefix,
            root_prefix
        );

        fs::write(index_dir.join("index.html"), release_html).unwrap();
    };

    if release.index_page {
        let release_permalink = &release.permalink;
        let release_prefix = format!("{release_permalink}/");

        render(
            &build.dir,
            ReleasePrefix(&release_prefix),
            RootPrefix("")
        );
    } else {
        render(
            &release_dir,
            ReleasePrefix(""),
            RootPrefix("../")
        );
    }

    if let Some(base_url) = &catalog.base_url {
        // Render m3u playlist
        if release.m3u {
            let r_m3u = m3u::generate_for_release(
                base_url,
                catalog,
                release
            );

            fs::write(release_dir.join(M3U_PLAYLIST_FILENAME), r_m3u).unwrap();
        }

        // Render feeds
        if release.feeds.any_requested() {
            render_release_feeds(
                base_url,
                build,
                catalog,
                release,
                &release_dir
            );
        }

        // Render release embed pages
        if release.embedding {
            let root_prefix = if release.index_page { RootPrefix("") } else { RootPrefix("../") };

            // Render embed codes page (where people copy the iframe code)

            let embed_codes_dir = release_dir.join("embed_codes");

            fs::create_dir_all(&embed_codes_dir).unwrap();

            let embed_codes_html = release_embed_codes_html(
                base_url,
                build,
                catalog,
                release,
                root_prefix
            );

            fs::write(embed_codes_dir.join("index.html"), &embed_codes_html).unwrap();

            // Render embed page (which contains the actual embedded player)

            let embed_dir = release_dir.join("embed");

            fs::create_dir_all(&embed_dir).unwrap();

            let embed_html = release_embed_html(
                base_url,
                build,
                catalog,
                release,
                root_prefix
            );

            fs::write(embed_dir.join("index.html"), &embed_html).unwrap();
        }
    }

    // Write zip archives and release extras
    match release.download_access {
        DownloadAccessBundle::Code { .. } |
        DownloadAccessBundle::Free |
        DownloadAccessBundle::Paycurtain { .. } => {
            for asset in &release.archives {
                // Copy the zip archive (from cache) to the build
                let asset_basename = &release.asset_basename;
                let archive_filename = format!("{asset_basename}.zip");

                let hash = hash_with_salt(&catalog.url_salt, |hasher| {
                    release.permalink.hash(hasher);
                    asset.key.hash(hasher);
                    archive_filename.hash(hasher);
                });

                let hash_dir = release_dir
                    .join(&asset.key)
                    .join(hash);

                fs::create_dir_all(&hash_dir).unwrap();

                let target_path = hash_dir.join(&archive_filename);

                hard_link_or_copy(&asset.path, target_path);

                build.stats.add_archive(asset.size);
            }

            // Write release extras for discrete download access (outside of archives/zips)
            if release.extra_downloads.separate {
                for extra in &release.extras {
                    let hash = hash_with_salt(&catalog.url_salt, |hasher| {
                        release.permalink.hash(hasher);
                        "extras".hash(hasher);
                        extra.sanitized_filename.hash(hasher);
                    });

                    let hash_dir = release_dir
                        .join("extras")
                        .join(hash);

                    fs::create_dir_all(&hash_dir).unwrap();

                    let target_path = hash_dir.join(&extra.sanitized_filename);

                    hard_link_or_copy(&extra.path, target_path);

                    build.stats.add_extra(extra.size);
                }
            }
        }
        DownloadAccessBundle::Disabled |
        DownloadAccessBundle::External { .. } => ()
    }

    // Render release download/purchase/unlock page
    if release.download_assets_available() {
        match &release.download_access {
            DownloadAccessBundle::Code { download_codes, unlock_info } => {
                let t_unlock_permalink = *build.locale.translations.unlock_permalink;
                let unlock_page_hash = hash_with_salt(&catalog.url_salt, |hasher| {
                    release.permalink.hash(hasher);
                    t_unlock_permalink.hash(hasher);
                });

                let unlock_page_dir = release_dir
                    .join(t_unlock_permalink)
                    .join(unlock_page_hash);

                let unlock_html = release_unlock_html(
                    build,
                    catalog,
                    release,
                    unlock_info
                );

                fs::create_dir_all(&unlock_page_dir).unwrap();

                fs::write(unlock_page_dir.join("index.html"), unlock_html).unwrap();

                let download_html = release_download_html(
                    build,
                    catalog,
                    release
                );
                let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                let download_dir = release_dir
                    .join(t_downloads_permalink);

                for code in download_codes {
                    let code_dir = download_dir.join(code);

                    fs::create_dir_all(&code_dir).unwrap();

                    fs::write(code_dir.join("index.html"), &download_html).unwrap();
                }
            }
            DownloadAccessBundle::Disabled => (),
            DownloadAccessBundle::External { .. } => (),
            DownloadAccessBundle::Free  => {
                let download_html = release_download_html(
                    build,
                    catalog,
                    release
                );
                let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                let download_page_hash = hash_with_salt(&catalog.url_salt, |hasher| {
                    release.permalink.hash(hasher);
                    t_downloads_permalink.hash(hasher);
                });

                let download_page_dir = release_dir
                    .join(t_downloads_permalink)
                    .join(download_page_hash);

                fs::create_dir_all(&download_page_dir).unwrap();

                fs::write(download_page_dir.join("index.html"), download_html).unwrap();
            }
            DownloadAccessBundle::Paycurtain { payment_info, price } => {
                if let Some(payment_info) = payment_info {
                    let t_purchase_permalink = *build.locale.translations.purchase_permalink;
                    let purchase_page_hash = hash_with_salt(&catalog.url_salt, |hasher| {
                        release.permalink.hash(hasher);
                        t_purchase_permalink.hash(hasher);
                    });

                    let purchase_page_dir = release_dir
                        .join(t_purchase_permalink)
                        .join(purchase_page_hash);

                    let purchase_html = release_purchase_html(
                        build,
                        catalog,
                        payment_info,
                        price,
                        release
                    );

                    fs::create_dir_all(&purchase_page_dir).unwrap();

                    fs::write(purchase_page_dir.join("index.html"), purchase_html).unwrap();

                    let download_html = release_download_html(
                        build,
                        catalog,
                        release
                    );
                    let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                    let download_page_hash = hash_with_salt(&catalog.url_salt, |hasher| {
                        release.permalink.hash(hasher);
                        t_downloads_permalink.hash(hasher);
                    });

                    let download_page_dir = release_dir
                        .join(t_downloads_permalink)
                        .join(download_page_hash);

                    fs::create_dir_all(&download_page_dir).unwrap();

                    fs::write(download_page_dir.join("index.html"), download_html).unwrap();
                } else {
                    let release_title = &release.title;
                    let message = format!("No payment info specified for release '{release_title}', no purchase/download option will be displayed for this release.");
                    build.warning(message);
                }
            }
        }
    }
}

fn render_release_feeds(
    base_url: &SiteUrl,
    build: &mut Build,
    catalog: &ProcCatalog,
    release: &ProcRelease,
    release_dir: &Path
) {
    let prefix = Some(Prefix(&release.permalink));

    // Write feed image
    if let Some(feed_image) = &release.feed_image {
        let target_filename = feed_image_target_filename(feed_image);
        let target_path = release_dir.join(&target_filename);

        hard_link_or_copy(&feed_image.path, target_path);

        build.stats.add_image(feed_image.size);
    }

    let public_tracks = release.public_tracks();

    // Render atom feed
    if release.feeds.atom {
        // Assemble Atom feed data

        let mut authors = Vec::new();

        for artist in &release.main_artists {
            let author = AtomAuthor::from_lookup(artist, base_url, catalog);
            authors.push(author);
        }

        if catalog.show_support_artists {
            for artist in &release.support_artists {
                let author = AtomAuthor::from_lookup(artist, base_url, catalog);
                authors.push(author);
            }
        }

        let entries = public_tracks
            .iter()
            .map(|track| {
                let authors = track.artists
                    .iter()
                    .map(|artist| AtomAuthor::from_lookup(artist, base_url, catalog))
                    .collect::<Vec<AtomAuthor>>();

                let summary = if let Some(synopsis) = &track.synopsis {
                    AtomEntrySummary::Plain(synopsis)
                } else if let Some(html_and_stripped) = &track.more {
                    AtomEntrySummary::Html(&html_and_stripped.html)
                } else {
                    AtomEntrySummary::None
                };

                let title = {
                    let artists = track.artists.join(", ");
                    let title = &track.title;

                    format!("{artists} – {title}")
                };

                AtomEntry {
                    authors,
                    permalink: track.permalink.clone(),
                    summary,
                    title
                }
            })
            .collect::<Vec<AtomEntry>>();

        let feed_image = &release.feed_image;
        let subtitle = &release.synopsis;
        let title = &release.title;

        let atom_feed = AtomFeed {
            authors,
            entries,
            feed_image,
            subtitle,
            title
        };

        // Perform actual rendering

        atom::render_feed(
            &atom_feed,
            base_url,
            build,
            catalog,
            prefix
        );
    }

    // Render RSS feeds
    if release.feeds.any_rss_requested() {
        // Assemble RSS feed data

        let categories = release.podcast.categories
            .iter()
            .collect::<Vec<&PodcastCategory>>();

        let description = if let Some(synopsis) = &release.synopsis {
            RssDescription::Plain(synopsis)
        } else if let Some(html_and_stripped) = &release.more {
            RssDescription::Html(&html_and_stripped.html)
        } else {
            RssDescription::None
        };

        let explicit = release.podcast.explicit;

        let feed_image = &release.feed_image;

        let items = public_tracks
            .iter()
            .map(|track| {
                let audio = if let Some(track_audio) = &track.audio {
                    if let Some(rss_audio_asset) = rss::select_suitable_audio_asset(&track_audio) {
                        let duration = track_audio.duration;
                        let size = rss_audio_asset.size;
                        let source_type = rss_audio_asset.format.source_type();

                        let format_dir = &rss_audio_asset.key;
                        let format_extension = rss_audio_asset.extension();
                        let asset_basename = &track.asset_basename;
                        let track_filename = format!("{asset_basename}{format_extension}");

                        let track_hash = hash_with_salt(&catalog.url_salt, |hasher| {
                            track.permalink.hash(hasher);
                            format_dir.hash(hasher);
                            track_filename.hash(hasher);
                        });

                        // TODO: track path (as written in the build dir) should be provided by a
                        // shared generic helper everywhere?
                        let track_permalink = &track.permalink;
                        let track_filename_urlencoded = urlencoding::encode(&track_filename);
                        let filepath = format!("{track_permalink}/{format_dir}/{track_hash}/{track_filename_urlencoded}");
                        let url = file_url(base_url, filepath);

                        let rss_item_audio = RssItemAudio {
                            duration,
                            size,
                            source_type,
                            url
                        };

                        Some(rss_item_audio)
                    } else {
                        // TODO: We should probably register an error here in case the streaming
                        // format is not podcast compatible (e.g. if the user requests as-is
                        // streaming formats, but does not provide mp3).

                        None
                    }
                } else {
                    None
                };

                let cover_url = if let Some(cover) = &track.cover {
                    // According to apple's specification "Artwork must be a minimum size
                    // of 1400 x 1400 pixels and a maximum size of 3000 x 3000 pixels, in
                    // JPEG or PNG format".
                    // Also "Confirm your art does not contain an Alpha Channel."
                    // (https://help.apple.com/itc/podcasts_connect/#/itcb54353390)
                    let asset = cover.largest();
                    let target_filename = cover_image_target_filename(asset, &cover.content_hash);

                    let track_permalink = &track.permalink;

                    let image_url = file_url(base_url, format!("{track_permalink}/{target_filename}"));

                    Some(image_url)
                } else if let Some(cover) = &release.cover {
                    // According to apple's specification "Artwork must be a minimum size
                    // of 1400 x 1400 pixels and a maximum size of 3000 x 3000 pixels, in
                    // JPEG or PNG format".
                    // Also "Confirm your art does not contain an Alpha Channel."
                    // (https://help.apple.com/itc/podcasts_connect/#/itcb54353390)
                    let asset = cover.largest();
                    let target_filename = cover_image_target_filename(asset, &cover.content_hash);

                    let release_permalink = &release.permalink;

                    let image_url = file_url(base_url, format!("{release_permalink}/{target_filename}"));

                    Some(image_url)
                } else {
                    None
                };

                let description = if let Some(synopsis) = &track.synopsis {
                    RssDescription::Plain(synopsis)
                } else if let Some(html_and_stripped) = &track.more {
                    RssDescription::Html(&html_and_stripped.html)
                } else {
                    RssDescription::None
                };

                let explicit = track.podcast_explicit;

                let title = {
                    let artists = track.artists.join(", ");
                    let title = &track.title;

                    format!("{artists} – {title}")
                };

                let url = page_index_url(base_url, catalog, &track.permalink);

                RssItem {
                    audio,
                    cover_url,
                    description,
                    explicit,
                    title,
                    url
                }
            })
            .collect::<Vec<RssItem>>();

        let title = &catalog.title;

        let rss_channel = RssChannel {
            categories,
            description,
            explicit,
            feed_image,
            items,
            title
        };

        // Perform actual rendering

        rss::render_feeds(
            base_url,
            build,
            catalog,
            &release.feeds,
            prefix,
            &rss_channel
        );
    }

    // Render subscription choices page

    let subscribe_dir = release_dir.join(*build.locale.translations.subscribe_permalink);

    fs::create_dir_all(&subscribe_dir).unwrap();

    let subscribe_html = subscribe_html(
        base_url,
        build,
        catalog,
        prefix,
        RootPrefix("../../"),
        &release.title
    );

    fs::write(subscribe_dir.join("index.html"), subscribe_html).unwrap();
}
