// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;
use std::path::Path;

use faircamp_core::{
    PodcastCategory,
    ProcArtist,
    ProcSite,
    ProcTrackWithMultitrackContext,
    SiteUrl
};
use faircamp_util::ffs;
use faircamp_util::{
    hard_link_or_copy,
    hash_with_salt
};

use crate::{
    ArtistPrefix,
    Build,
    Prefix,
    RootPrefix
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
use crate::feeds::rss;
use crate::m3u;
use crate::m3u::M3U_PLAYLIST_FILENAME;
use crate::pages::{
    artist_html,
    artist_opengraph_metadata,
    subscribe_html
};
use crate::paths::{
    artist_image_target_filename,
    cover_image_target_filename,
    feed_image_target_filename,
    file_url,
    page_index_url
};
use crate::redirect_html;
use crate::write_background_image;

pub fn render_artist(
    artist: &ProcArtist,
    build: &mut Build,
    site: &ProcSite,
) -> Result<(), ffs::Error> {
    let artist_dir = build.dir.join(&artist.permalink);

    build.reserve_filename(artist.permalink.clone());

    ffs::create_dir_all(&artist_dir)?;

    if let Some(base_url) = &site.base_url {
        // Render artist m3u playlist
        if artist.m3u {
            let r_m3u = m3u::generate_for_artist(&artist, base_url, site);
            ffs::write(artist_dir.join(M3U_PLAYLIST_FILENAME), r_m3u)?;
        }

        // Render artist feeds
        if artist.feeds.any_requested() {
            render_artist_feeds(
                artist,
                &artist_dir,
                base_url,
                build,
                site
            )?;
        }
    }

    // Write artist theme background image (dark)
    if let Some(dark) = &artist.theme.dark {
        if let Some(asset) = &dark.background_image {
            write_background_image(
                asset,
                build
            )?;
        }
    }

    // Write artist theme background image (light)
    if let Some(light) = &artist.theme.light {
        if let Some(asset) = &light.background_image {
            write_background_image(
                asset,
                build
            )?;
        }
    }

    // Write artist image
    if let Some(artist_image) = &artist.image {
        for asset in &artist_image.all_assets() {
            let target_filename = artist_image_target_filename(asset, &artist_image.content_hash);
            let target_path = artist_dir.join(&target_filename);

            hard_link_or_copy(&asset.path, target_path)?;

            build.stats.add_image(asset.size);
        }
    }

    // Write artist page
    if let Some(url) = &artist.external_page {
        // Redirect permalink to external page

        let html = redirect_html(
            build,
            None,
            site,
            url
        );

        ffs::write(artist_dir.join("index.html"), html)?;
    } else {
        let render_local_page = |
            artist_prefix: ArtistPrefix,
            index_dir: &Path,
            root_prefix: RootPrefix
        | -> Result<(), ffs::Error> {
            let artist_html = artist_html(
                artist,
                artist_prefix,
                build,
                root_prefix,
                site
            );

            ffs::write(index_dir.join("index.html"), artist_html)
        };

        if artist.homepage {
            // Render page as homepage

            let artist_permalink = &artist.permalink;
            let artist_prefix = format!("{artist_permalink}/");

            render_local_page(
                ArtistPrefix::new(&artist_prefix),
                build.dir,
                RootPrefix::new("")
            )?;

            // Redirect permalink to homepage

            let opengraph_meta = if artist.platform_integration.enabled() &&
                let Some(base_url) = &site.base_url
            {
                let opengraph_meta = artist_opengraph_metadata(
                    artist,
                    base_url,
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

            ffs::write(artist_dir.join("index.html"), html)?;
        } else {
            // Render page under permalink

            render_local_page(
                ArtistPrefix::new(""),
                &artist_dir,
                RootPrefix::new("../")
            )?;
        }
    }

    Ok(())
}

fn render_artist_feeds(
    artist: &ProcArtist,
    artist_dir: &Path,
    base_url: &SiteUrl,
    build: &mut Build,
    site: &ProcSite
) -> Result<(), ffs::Error> {
    let artist_permalink = &artist.permalink;
    let artist_prefix = format!("{artist_permalink}/");
    let prefix = Some(Prefix::new(&artist_prefix));

    // Write feed image
    if let Some(feed_image) = &artist.feed_image {
        let target_filename = feed_image_target_filename(feed_image);
        let target_path = artist_dir.join(&target_filename);

        hard_link_or_copy(&feed_image.path, target_path)?;

        build.stats.add_image(feed_image.size);
    }

    let public_tracks_in_feed_order = site.public_tracks_for_artist_in_feed_order(&artist.name);

    if artist.feeds.atom {
        let authors = vec![AtomAuthor::from_artist(artist, base_url, site)];
        let feed_image = &artist.feed_image;

        let entries = public_tracks_in_feed_order
            .iter()
            .map(|track_with_multitrack_context| {
                let track = &track_with_multitrack_context.track;

                let authors = track.artists
                    .iter()
                    .map(|artist| AtomAuthor::from_lookup(artist, base_url, site))
                    .collect::<Vec<AtomAuthor>>();

                let published = track.published
                    .or({
                        track_with_multitrack_context.multitrack
                            .and_then(|multitrack| multitrack.published)
                    });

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

                let updated = track.updated
                    .or({
                        track_with_multitrack_context.multitrack
                            .and_then(|multitrack| multitrack.updated)
                    });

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

        let subtitle = &artist.synopsis;
        let title = &artist.name;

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
    if artist.feeds.any_rss_requested() {
        // Assemble RSS feed data

        let categories = artist.podcast.categories
            .iter()
            .collect::<Vec<&PodcastCategory>>();

        let description = if let Some(synopsis) = &artist.synopsis {
            RssDescription::Plain(synopsis)
        } else if let Some(html_and_stripped) = &artist.more {
            RssDescription::Html(&html_and_stripped.html)
        } else {
            RssDescription::None
        };

        let explicit = artist.podcast.explicit;
        let feed_image = &artist.feed_image;

        let items = public_tracks_in_feed_order
            .iter()
            .map(|track_with_multitrack_context| {
                let ProcTrackWithMultitrackContext { multitrack, track } = &track_with_multitrack_context;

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
                } else if let Some(multitrack) = multitrack {
                    if let Some(cover) = &multitrack.cover {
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

                let pub_date = track.published
                    .or({
                        track_with_multitrack_context.multitrack
                            .and_then(|multitrack| multitrack.published)
                    });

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

        let title = &artist.name;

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
            &artist.feeds,
            prefix,
            &rss_channel,
            site
        )?;
    }

    // Render subscription choices page

    let subscribe_dir = artist_dir.join(*build.locale.translations.subscribe_permalink);

    ffs::create_dir_all(&subscribe_dir)?;

    let subscribe_html = subscribe_html(
        base_url,
        build,
        &artist.feeds,
        prefix,
        RootPrefix::new("../../"),
        site,
        &artist.theme,
        &artist.name
    );

    ffs::write(subscribe_dir.join("index.html"), subscribe_html)?;

    Ok(())
}
