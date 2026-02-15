// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::hash::Hash;

use indoc::formatdoc;

use faircamp_core::{
    PodcastCategory,
    ProcAudioFormat,
    ProcCatalog,
    ProcFlatRelease,
    ProcTrackWithReleaseContext,
    SiteUrl
};
use faircamp_util::{
    hard_link_or_copy,
    hash_with_salt
};

use crate::{
    Build,
    RootPrefix
};
use crate::favicon;
use crate::feeds::{
    ATOM_FILENAME,
    GENERIC_RSS_FILENAME,
    MEDIA_RSS_FILENAME,
    PODCAST_RSS_FILENAME
};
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
use crate::feeds::generic_rss;
use crate::feeds::media_rss;
use crate::feeds::podcast_rss;
use crate::feeds::rss;
use crate::m3u;
use crate::m3u::M3U_PLAYLIST_FILENAME;
use crate::scripts;
use crate::styles;
use crate::{
    render_artist,
    render_release,
    render_track
};
use crate::pages::{index_html, subscribe_html};
use crate::paths::{
    artist_image_target_filename,
    cover_image_target_filename,
    feed_image_target_filename,
    file_url,
    page_index_url
};
use crate::write_background_image;

/// If the subscribe page permalink we have in our translations collides with
/// any of the artist or release permalinks, we prepend underscores to it
/// until there is no collision anymore.
fn compute_subscribe_permalink(
    build: &Build,
    catalog: &ProcCatalog
) -> String {
    let mut subscribe_permalink = build.locale.translations.subscribe_permalink.to_string();

    while catalog.artists
            .iter()
            .any(|artist| artist.permalink == subscribe_permalink) ||
        catalog.releases
            .iter()
            .any(|flat_release| {
                match flat_release {
                    ProcFlatRelease::Multitrack(release) => {
                        release.permalink == subscribe_permalink ||
                        release.tracks
                            .iter()
                            .any(|track| track.permalink == subscribe_permalink)
                    }
                    ProcFlatRelease::Track(track) => {
                        track.permalink == subscribe_permalink
                    }
                }
            })
    {
        subscribe_permalink = format!("_{subscribe_permalink}");
    }

    subscribe_permalink
}

pub fn render_catalog(
    build: &mut Build,
    catalog: &ProcCatalog
) -> Result<(), String> {
    // We always reserve the root index.html file. It might be rendered either
    // by the catalog or by an artist, release or track though.
    build.reserve_filename("index.html");

    let mut subscribe_permalink = None;

    // Rendering of the actual pages (html) depends on asset hashes
    // (for css/favicon/js assets) being available, hence these are first
    // second thing we compute.

    favicon::write(
        build,
        &catalog.favicon
    );

    scripts::generate(
        build,
        catalog
    );

    styles::generate(
        build,
        catalog
    );

    // TODO: This warning should happen elsewhere, disconnected from
    // imperative build flow (i.e. either in terminal or in GUI)
    if catalog.home_image.as_ref().is_some_and(|artist_image| artist_image.description.is_none()) {
        eprintln!("The catalog home image is missing an image description.");
    }

    if let Some(base_url) = &catalog.base_url {
        // Render M3U playlist
        if catalog.m3u {
            let r_m3u = m3u::generate_for_catalog(catalog);
            fs::write(build.dir.join(M3U_PLAYLIST_FILENAME), r_m3u).unwrap();
            build.reserve_filename(M3U_PLAYLIST_FILENAME);
        }

        if catalog.feeds.any_requested() {
            let permalink = render_catalog_feeds(
                base_url,
                build,
                catalog
            );

            subscribe_permalink = Some(permalink);
        }
    }

    // Write catalog homepage theme background image (dark)
    if let Some(dark) = &catalog.theme.dark {
        if let Some(asset) = &dark.background_image {
            write_background_image(
                asset,
                build
            );
        }
    }

    // Write catalog homepage theme background image (light)
    if let Some(light) = &catalog.theme.light {
        if let Some(asset) = &light.background_image {
            write_background_image(
                asset,
                build
            );
        }
    }

    // Write catalog homepage poster image
    if let Some(artist_image) = &catalog.home_image {
        for asset in &artist_image.all_assets() {
            let target_filename = artist_image_target_filename(asset, &artist_image.content_hash);
            let target_path = build.dir.join(&target_filename);

            hard_link_or_copy(&asset.path, target_path);

            build.stats.add_image(asset.size);
        }
    }

    // TODO: Must be made conditional on whether we already render some other index_page!
    // Write catalog homepage (page for all releases)
    let index_html = index_html(
        build,
        catalog,
        &subscribe_permalink
    );
    fs::write(build.dir.join("index.html"), index_html).unwrap();

    // Render feeds, image, pages, etc. for artists
    for artist in &catalog.artists {
        render_artist(
            &artist,
            build,
            catalog
        );
    }

    // Render pages for each multitrack (including playlists, track pages,
    // embeds, etc.) or track release
    for flat_release in &catalog.releases {
        match flat_release {
            ProcFlatRelease::Multitrack(release) => {
                render_release(
                    build,
                    catalog,
                    &release
                );

                // Render pages for each track
                for track in &release.tracks {
                    render_track(
                        build,
                        catalog,
                        Some(release),
                        &track
                    );
                }
            }
            ProcFlatRelease::Track(track) => {
                render_track(
                    build,
                    catalog,
                    None,
                    &track
                );
            }
        }
    }

    // Must be the last step because we need to check for collisions against
    // everything we wrote to the build directory ourselves beforehand.
    if let Err(collisions) = write_user_assets(build, catalog) {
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

    // Report on all things that could (due to configuration/missing data) NOT
    // be generated (although the user might intuitively expect them to be).
    if catalog.base_url.is_none() {
        let mut not_generated = Vec::new();

        if catalog.embeds_requested() {
            not_generated.push("Embeds");
        }

        if catalog.opengraph {
            not_generated.push("Open Graph meta tags");
        }

        if catalog.feeds.any_requested() {
            not_generated.push("Feeds");
        }

        if catalog.m3u_requested() {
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

/// On completion this also returns the subscribe permalink (which needs to be
/// dynamically constructed because it can collide with other permalinks on
/// the page.
fn render_catalog_feeds(
    base_url: &SiteUrl,
    build: &mut Build,
    catalog: &ProcCatalog
) -> String {
    // Write feed image
    if let Some(feed_image) = &catalog.feed_image {
        let target_filename = feed_image_target_filename(feed_image);
        let target_path = build.dir.join(&target_filename);

        hard_link_or_copy(&feed_image.path, target_path);

        build.reserve_filename(target_filename);
        build.stats.add_image(feed_image.size);
    }

    // TODO: We probably want to sort these?
    let public_tracks = catalog.public_tracks();

    if catalog.feeds.atom {
        // If any catalog artist is associated with the index page, include
        // them as author of the catalog feed
        let authors = if let Some(artist) = catalog.artists
            .iter()
            .find(|artist| artist.index_page)
        {
            vec![AtomAuthor::from_artist(artist, base_url, catalog)]
        } else {
            Vec::new()
        };

        let entries = public_tracks
            .iter()
            .map(|track_with_release_context| {
                let track = &track_with_release_context.track;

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

        let feed_image = &catalog.feed_image;
        let subtitle = &catalog.synopsis;
        let title = &catalog.title;

        let atom_feed = AtomFeed {
            authors,
            entries,
            feed_image,
            subtitle,
            title
        };

        atom::render_feed(
            &atom_feed,
            base_url,
            build,
            catalog,
            None
        );

        build.reserve_filename(ATOM_FILENAME);
    }

    if catalog.feeds.any_rss_requested() {
        // Assemble RSS feed data

        let categories = catalog.podcast.categories
            .iter()
            .collect::<Vec<&PodcastCategory>>();

        let description = if let Some(synopsis) = &catalog.synopsis {
            RssDescription::Plain(synopsis)
        } else if let Some(html_and_stripped) = &catalog.more {
            RssDescription::Html(&html_and_stripped.html)
        } else {
            RssDescription::None
        };

        let explicit = catalog.podcast.explicit;

        let feed_image = &catalog.feed_image;

        let items = public_tracks
            .iter()
            .map(|track_with_release_context| {
                let ProcTrackWithReleaseContext { release, track } = &track_with_release_context;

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
                } else if let Some(release) = release {
                    if let Some(cover) = &release.cover {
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
                    }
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

        if catalog.feeds.generic_rss {
            generic_rss::render_generic_rss(
                base_url,
                build,
                catalog,
                None,
                &rss_channel
            );

            build.reserve_filename(GENERIC_RSS_FILENAME);
        }

        if catalog.feeds.media_rss {
            media_rss::render_media_rss(
                base_url,
                build,
                catalog,
                None,
                &rss_channel
            );

            build.reserve_filename(MEDIA_RSS_FILENAME);
        }

        if catalog.feeds.podcast_rss {
            podcast_rss::render_podcast_rss(
                base_url,
                build,
                catalog,
                None,
                &rss_channel
            );

            build.reserve_filename(PODCAST_RSS_FILENAME);
        }
    }

    // The page presenting subscription choices for the catalog competes with
    // all artist+release permalinks, therefore we do a build-time
    // computation to determine a conflict-free permalink for it (which starts
    // with our desired translation and adds additional characters if
    // needed).
    let subscribe_permalink = compute_subscribe_permalink(build, catalog);

    // Render subscription choices page

    let subscribe_dir = build.dir.join(&subscribe_permalink);

    fs::create_dir_all(&subscribe_dir).unwrap();

    let subscribe_html = subscribe_html(
        base_url,
        build,
        catalog,
        None,
        RootPrefix("../"),
        &catalog.title
    );

    fs::write(subscribe_dir.join("index.html"), subscribe_html).unwrap();

    build.reserve_filename(&subscribe_permalink);

    subscribe_permalink
}

// Writing user-provided extra site assets entails detecting collisions
// against all the directories/files we wrote ourselves already (which can
// only be done after we have written them, hence this should be called
// as the last build step).
fn write_user_assets(
    build: &mut Build,
    catalog: &ProcCatalog
) -> Result<(), Vec<String>> {
    let mut collisions = Vec::new();

    for site_asset in &catalog.site_assets {
        if build.reserve_filename(site_asset.filename.clone()) {
            let target_path = build.dir.join(&site_asset.filename);

            hard_link_or_copy(&site_asset.path, target_path);
        } else {
            collisions.push(site_asset.filename.clone());
        }
    }

    match collisions.is_empty() {
        true => Ok(()),
        false => Err(collisions)
    }
}
