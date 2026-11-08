// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;
use std::path::Path;

use faircamp_core::{
    DownloadAccessBundle,
    PodcastCategory,
    Presentation,
    ProcMultitrack,
    ProcSite,
    SiteUrl
};
use faircamp_util::ffs;
use faircamp_util::{hard_link_or_copy, hash_with_salt};

use crate::{
    Build,
    MultitrackPrefix,
    Prefix,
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
    multitrack_album_html,
    multitrack_embed_codes_html,
    multitrack_embed_html,
    multitrack_download_html,
    multitrack_opengraph_metadata,
    multitrack_podcast_html,
    multitrack_purchase_html,
    multitrack_unlock_html,
    subscribe_html
};
use crate::redirect_html;
use crate::write_background_image;

pub fn render_multitrack(
    build: &mut Build,
    multitrack: &ProcMultitrack,
    site: &ProcSite
) -> Result<(), ffs::Error> {
    let multitrack_dir = build.dir.join(&multitrack.permalink);

    build.reserve_filename(multitrack.permalink.clone());

    // Write multitrack dir
    ffs::create_dir_all(&multitrack_dir)?;

    // Write multitrack theme background image (dark)
    if let Some(dark) = &multitrack.theme.dark {
        if let Some(asset) = &dark.background_image {
            write_background_image(
                asset,
                build
            )?;
        }
    }

    // Write multitrack theme background image (light)
    if let Some(light) = &multitrack.theme.light {
        if let Some(asset) = &light.background_image {
            write_background_image(
                asset,
                build
            )?;
        }
    }

    // Write multitrack cover image
    if let Some(cover) = &multitrack.cover {
        for asset in &cover.all_assets() {
            let target_filename = cover_image_target_filename(asset, &cover.content_hash);
            let target_path = multitrack_dir.join(&target_filename);

            hard_link_or_copy(&asset.path, target_path)?;

            build.stats.add_image(asset.size);
        }
    }

    // Render multitrack page
    if let Some(url) = &multitrack.external_page {
        // Redirect permalink to external page

        let html = redirect_html(
            build,
            None,
            site,
            url
        );

        ffs::write(multitrack_dir.join("index.html"), html)?;
    } else {
        let render_local_page = |
            index_dir: &Path,
            multitrack_prefix: MultitrackPrefix,
            root_prefix: RootPrefix
        | {
            let multitrack_html = match multitrack.presentation {
                Presentation::Album => {
                    multitrack_album_html(
                        build,
                        multitrack,
                        multitrack_prefix,
                        root_prefix,
                        site
                    )
                }
                Presentation::Podcast => {
                    multitrack_podcast_html(
                        build,
                        multitrack,
                        multitrack_prefix,
                        root_prefix,
                        site
                    )
                }
            };

            ffs::write(index_dir.join("index.html"), multitrack_html)
        };

        // Write multitrack page
        if multitrack.homepage {
            // Render page as homepage

            let multitrack_permalink = &multitrack.permalink;
            let multitrack_prefix = format!("{multitrack_permalink}/");

            render_local_page(
                &build.dir,
                MultitrackPrefix::new(&multitrack_prefix),
                RootPrefix::new("")
            )?;

            // Redirect permalink to homepage

            let opengraph_meta = if multitrack.platform_integration.enabled() &&
                let Some(base_url) = &site.base_url
            {
                let opengraph_meta = multitrack_opengraph_metadata(
                    base_url,
                    multitrack,
                    site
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

            ffs::write(multitrack_dir.join("index.html"), html)?;
        } else {
            // Render page under permalink

            render_local_page(
                &multitrack_dir,
                MultitrackPrefix::new(""),
                RootPrefix::new("../")
            )?;
        }
    }

    if let Some(base_url) = &site.base_url {
        // Render m3u playlist
        if multitrack.m3u {
            let r_m3u = m3u::generate_for_multitrack(
                base_url,
                multitrack,
                site
            );

            ffs::write(multitrack_dir.join(M3U_PLAYLIST_FILENAME), r_m3u)?;
        }

        // Render feeds
        if multitrack.feeds.any_requested() {
            render_multitrack_feeds(
                base_url,
                build,
                multitrack,
                &multitrack_dir,
                site
            )?;
        }

        // Render multitrack embed pages
        if multitrack.embedding {
            // Render embed codes page (where people copy the iframe code)

            // If there is no streamable audio we do not render the embed
            // codes page. We do however always render the embeds themselves
            // because someone might have embedded the release before its
            // audio became unstreamable. For this we display a notice about
            // the tracks not being available for streaming in the embed.
            if multitrack.any_streamable_audio() {
                let embed_codes_dir = multitrack_dir.join("embed_codes");

                ffs::create_dir_all(&embed_codes_dir)?;

                let embed_codes_html = multitrack_embed_codes_html(
                    base_url,
                    build,
                    multitrack,
                    site
                );

                ffs::write(embed_codes_dir.join("index.html"), &embed_codes_html)?;
            }

            // Render embed page (which contains the actual embedded player)

            let embed_dir = multitrack_dir.join("embed");

            ffs::create_dir_all(&embed_dir)?;

            let embed_html = multitrack_embed_html(
                base_url,
                build,
                multitrack,
                site
            );

            ffs::write(embed_dir.join("index.html"), &embed_html)?;
        }
    }

    // Write zip archives and multitrack extras
    match multitrack.download_access {
        DownloadAccessBundle::Code { .. } |
        DownloadAccessBundle::Free |
        DownloadAccessBundle::Paycurtain { .. } => {
            for asset in &multitrack.archives {
                // Copy the zip archive (from cache) to the build
                let asset_basename = &multitrack.asset_basename;
                let archive_filename = format!("{asset_basename}.zip");

                let hash = hash_with_salt(&site.url_salt, |hasher| {
                    multitrack.permalink.hash(hasher);
                    asset.key.hash(hasher);
                    archive_filename.hash(hasher);
                });

                let hash_dir = multitrack_dir
                    .join(&asset.key)
                    .join(hash);

                ffs::create_dir_all(&hash_dir)?;

                let target_path = hash_dir.join(&archive_filename);

                hard_link_or_copy(&asset.path, target_path)?;

                build.stats.add_archive(asset.size);
            }

            // Write multitrack extras for discrete download access (outside of archives/zips)
            if multitrack.extra_downloads.separate() {
                for extra in &multitrack.extras {
                    let hash = hash_with_salt(&site.url_salt, |hasher| {
                        multitrack.permalink.hash(hasher);
                        "extras".hash(hasher);
                        extra.sanitized_filename.hash(hasher);
                    });

                    let hash_dir = multitrack_dir
                        .join("extras")
                        .join(hash);

                    ffs::create_dir_all(&hash_dir)?;

                    let target_path = hash_dir.join(&extra.sanitized_filename);

                    hard_link_or_copy(&extra.path, target_path)?;

                    build.stats.add_extra(extra.size);
                }
            }
        }
        DownloadAccessBundle::Disabled |
        DownloadAccessBundle::External { .. } => ()
    }

    // Render multitrack download/purchase/unlock page
    if multitrack.download_assets_available() {
        match &multitrack.download_access {
            DownloadAccessBundle::Code { download_codes, unlock_info } => {
                let t_unlock_permalink = *build.locale.translations.unlock_permalink;
                let unlock_page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    multitrack.permalink.hash(hasher);
                    t_unlock_permalink.hash(hasher);
                });

                let unlock_page_dir = multitrack_dir
                    .join(t_unlock_permalink)
                    .join(unlock_page_hash);

                let unlock_html = multitrack_unlock_html(
                    build,
                    multitrack,
                    site,
                    unlock_info
                );

                ffs::create_dir_all(&unlock_page_dir)?;

                ffs::write(unlock_page_dir.join("index.html"), unlock_html)?;

                let download_html = multitrack_download_html(
                    build,
                    multitrack,
                    site
                );
                let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                let download_dir = multitrack_dir
                    .join(t_downloads_permalink);

                for code in download_codes {
                    let code_dir = download_dir.join(code);

                    ffs::create_dir_all(&code_dir)?;

                    ffs::write(code_dir.join("index.html"), &download_html)?;
                }
            }
            DownloadAccessBundle::Disabled => (),
            DownloadAccessBundle::External { .. } => (),
            DownloadAccessBundle::Free  => {
                let download_html = multitrack_download_html(
                    build,
                    multitrack,
                    site
                );
                let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                let download_page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    multitrack.permalink.hash(hasher);
                    t_downloads_permalink.hash(hasher);
                });

                let download_page_dir = multitrack_dir
                    .join(t_downloads_permalink)
                    .join(download_page_hash);

                ffs::create_dir_all(&download_page_dir)?;

                ffs::write(download_page_dir.join("index.html"), download_html)?;
            }
            DownloadAccessBundle::Paycurtain { payment_info, price } => {
                let t_purchase_permalink = *build.locale.translations.purchase_permalink;
                let purchase_page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    multitrack.permalink.hash(hasher);
                    t_purchase_permalink.hash(hasher);
                });

                let purchase_page_dir = multitrack_dir
                    .join(t_purchase_permalink)
                    .join(purchase_page_hash);

                let purchase_html = multitrack_purchase_html(
                    build,
                    multitrack,
                    payment_info.as_deref(),
                    price,
                    site
                );

                ffs::create_dir_all(&purchase_page_dir)?;

                ffs::write(purchase_page_dir.join("index.html"), purchase_html)?;

                let download_html = multitrack_download_html(
                    build,
                    multitrack,
                    site
                );
                let t_downloads_permalink = *build.locale.translations.downloads_permalink;

                let download_page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    multitrack.permalink.hash(hasher);
                    t_downloads_permalink.hash(hasher);
                });

                let download_page_dir = multitrack_dir
                    .join(t_downloads_permalink)
                    .join(download_page_hash);

                ffs::create_dir_all(&download_page_dir)?;

                ffs::write(download_page_dir.join("index.html"), download_html)?;
            }
        }
    }

    Ok(())
}

fn render_multitrack_feeds(
    base_url: &SiteUrl,
    build: &mut Build,
    multitrack: &ProcMultitrack,
    multitrack_dir: &Path,
    site: &ProcSite
)-> Result<(), ffs::Error>  {
    let multitrack_permalink = &multitrack.permalink;
    let multitrack_prefix = format!("{multitrack_permalink}/");
    let prefix = Some(Prefix::new(&multitrack_prefix));

    // Write feed image
    if let Some(feed_image) = &multitrack.feed_image {
        let target_filename = feed_image_target_filename(feed_image);
        let target_path = multitrack_dir.join(&target_filename);

        hard_link_or_copy(&feed_image.path, target_path)?;

        build.stats.add_image(feed_image.size);
    }

    let public_tracks_in_feed_order = multitrack.public_tracks_in_feed_order();

    // Render atom feed
    if multitrack.feeds.atom {
        // Assemble Atom feed data

        let mut authors = Vec::new();

        for artist in &multitrack.artists {
            let author = AtomAuthor::from_lookup(artist, base_url, site);
            authors.push(author);
        }

        let entries = public_tracks_in_feed_order
            .iter()
            .map(|track| {
                let authors = track.artists
                    .iter()
                    .map(|artist| AtomAuthor::from_lookup(artist, base_url, site))
                    .collect::<Vec<AtomAuthor>>();

                let published = track.published.or(multitrack.published);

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

                let updated = track.updated.or(multitrack.updated);

                // TODO: As we are falling back to multitrack values for
                // published/updated, it might happen that we silently
                // include a (multitrack) updated date/time that lies before
                // the (track) published date/time. We should check and catch
                // this. (here and elsewhere)
                //
                // TODO: Nothing stops the user from providing such misdated
                // values either, so maybe this is something we can check and
                // let them know at an earlier stage of building too.

                AtomEntry {
                    authors,
                    permalink: track.permalink.clone(),
                    published,
                    summary,
                    title,
                    updated
                }
            })
            .collect::<Vec<AtomEntry>>();

        let feed_image = &multitrack.feed_image;
        let subtitle = &multitrack.synopsis;
        let title = &multitrack.title;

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
            prefix,
            site
        )?;
    }

    // Render RSS feeds
    if multitrack.feeds.any_rss_requested() {
        // Assemble RSS feed data

        let categories = multitrack.podcast.categories
            .iter()
            .collect::<Vec<&PodcastCategory>>();

        let description = if let Some(synopsis) = &multitrack.synopsis {
            RssDescription::Plain(synopsis)
        } else if let Some(html_and_stripped) = &multitrack.more {
            RssDescription::Html(&html_and_stripped.html)
        } else {
            RssDescription::None
        };

        let explicit = multitrack.podcast.explicit;

        let feed_image = &multitrack.feed_image;

        let items = public_tracks_in_feed_order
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
                        let track_filename = format!("{asset_basename}.{format_extension}");

                        let track_hash = hash_with_salt(&site.url_salt, |hasher| {
                            track.permalink.hash(hasher);
                            format_dir.hash(hasher);
                            track_filename.hash(hasher);
                        });

                        // TODO: track path (as written in the build dir) should be provided by a
                        // shared generic helper everywhere?
                        let track_permalink = &track.permalink;
                        let track_filename_urlencoded = urlencoding::encode(&track_filename);
                        let filepath = format!("{track_permalink}/{format_dir}/{track_hash}/{track_filename_urlencoded}");
                        let streamable = track_audio.streamable;
                        let url = file_url(base_url, filepath);

                        let rss_item_audio = RssItemAudio {
                            duration,
                            size,
                            source_type,
                            streamable,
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
                } else if let Some(cover) = &multitrack.cover {
                    // According to apple's specification "Artwork must be a minimum size
                    // of 1400 x 1400 pixels and a maximum size of 3000 x 3000 pixels, in
                    // JPEG or PNG format".
                    // Also "Confirm your art does not contain an Alpha Channel."
                    // (https://help.apple.com/itc/podcasts_connect/#/itcb54353390)
                    let asset = cover.largest();
                    let target_filename = cover_image_target_filename(asset, &cover.content_hash);

                    let multitrack_permalink = &multitrack.permalink;

                    let image_url = file_url(base_url, format!("{multitrack_permalink}/{target_filename}"));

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

                let pub_date = track.published.or(multitrack.published);

                let title = {
                    let artists = track.artists.join(", ");
                    let title = &track.title;

                    format!("{artists} – {title}")
                };

                let url = page_index_url(base_url, &track.permalink, site);

                RssItem {
                    audio,
                    cover_url,
                    description,
                    explicit,
                    pub_date,
                    title,
                    url
                }
            })
            .collect::<Vec<RssItem>>();

        let title = &multitrack.title;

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
            &multitrack.feeds,
            prefix,
            &rss_channel,
            site
        )?;
    }

    // Render subscription choices page

    let subscribe_dir = multitrack_dir.join(*build.locale.translations.subscribe_permalink);

    ffs::create_dir_all(&subscribe_dir)?;

    let subscribe_html = subscribe_html(
        base_url,
        build,
        &multitrack.feeds,
        prefix,
        RootPrefix::new("../../"),
        site,
        &multitrack.theme,
        &multitrack.title
    );

    ffs::write(subscribe_dir.join("index.html"), subscribe_html)?;

    Ok(())
}
