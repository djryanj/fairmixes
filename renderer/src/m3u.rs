// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

/// M3U format reference:
/// - https://en.wikipedia.org/wiki/M3U
/// - https://docs.fileformat.com/audio/m3u/

use std::hash::Hash;

use indoc::formatdoc;

use faircamp_core::{
    ProcArtist,
    ProcArtistImage,
    ProcCatalog,
    ProcCover,
    ProcMultitrack,
    ProcRelease,
    ProcSite,
    ProcTrack,
    SiteUrl
};
use faircamp_util::hash_with_salt;

use crate::paths::{
    artist_image_target_filename,
    cover_image_target_filename,
    file_url
};

pub const M3U_PLAYLIST_FILENAME: &str = "playlist.m3u";

/// Return just the filename of the image asset best suited for use in M3U
/// playlists.
pub fn artist_playlist_image(artist_image: &ProcArtistImage) -> String {
    let asset = match &artist_image.fixed_max_480 {
        Some(fixed_max_480) => fixed_max_480,
        None => &artist_image.fixed_max_320
    };

    artist_image_target_filename(asset, &artist_image.content_hash)
}

pub fn cover_playlist_image(cover: &ProcCover) -> String {
    let asset = match &cover.max_480 {
        Some(max_480) => max_480,
        None => match &cover.max_320 {
            Some(max_320) => max_320,
            None => &cover.max_160
        }
    };

    cover_image_target_filename(asset, &cover.content_hash)
}

/// Generate complete content of an M3U playlist for all (public) releases of
/// an artist.
pub fn generate_for_artist(
    artist: &ProcArtist,
    base_url: &SiteUrl,
    site: &ProcSite
) -> String {
    let releases = site.public_releases_for_artist_in_release_order(artist);

    let r_releases = generate_releases(
        base_url,
        &releases,
        site
    );

    let artist_extimg = match &artist.image {
        Some(artist_image) => {
            let artist_permalink = &artist.permalink;
            let file_name = artist_playlist_image(artist_image);

            let artist_image_url = file_url(base_url, format!("{artist_permalink}/{file_name}"));

            format!("#EXTIMG:{artist_image_url}")
        }
        None => String::new()
    };

    let artist_name = &artist.name;

    formatdoc!(r#"
        #EXTM3U
        #EXTENC:UTF-8
        #PLAYLIST:{artist_name}
        {artist_extimg}
        {r_releases}
    "#)
}

/// Generate complete content of an M3U playlist for all (public) releases of
/// the catalog.
pub fn generate_for_catalog(
    base_url: &SiteUrl,
    catalog: &ProcCatalog,
    site: &ProcSite
) -> String {
    let catalog_title = &catalog.title;

    // TODO: Eventually follow up with Site<->Catalog separation
    let releases = site.public_releases_in_release_order();

    let r_releases = generate_releases(
        base_url,
        &releases,
        site
    );

    let catalog_extimg = match &catalog.image {
        Some(artist_image) => {
            let file_name = artist_playlist_image(artist_image);

            format!("#EXTIMG:{file_name}")
        }
        None => String::new()
    };

    formatdoc!(r#"
        #EXTM3U
        #EXTENC:UTF-8
        #PLAYLIST:{catalog_title}
        {catalog_extimg}
        {r_releases}
    "#)
}

/// Generate complete content of an M3U playlist for a multitrack release
pub fn generate_for_multitrack(
    base_url: &SiteUrl,
    multitrack: &ProcMultitrack,
    site: &ProcSite
) -> String {
    let multitrack_permalink = &multitrack.permalink;
    let multitrack_title = &multitrack.title;

    let r_tracks = generate_tracks(
        base_url,
        site,
        &multitrack.public_tracks_in_track_order()
    );

    let multitrack_extimg = match &multitrack.cover {
        Some(cover) => {
            let file_name = cover_playlist_image(cover);
            let url = file_url(base_url, format!("{multitrack_permalink}/{file_name}"));
            format!("#EXTIMG:{url}")
        }
        None => {
            String::new()
        }
    };

    formatdoc!(r#"
        #EXTM3U
        #EXTENC:UTF-8
        #PLAYLIST:{multitrack_title}
        {multitrack_extimg}
        #EXTALB:{multitrack_title}
        {r_tracks}
    "#)
}

pub fn generate_releases(
    base_url: &SiteUrl,
    releases: &[&ProcRelease],
    site: &ProcSite,
) -> String {
    releases
        .iter()
        .filter_map(|release| {
            match release {
                ProcRelease::Multitrack(multitrack) => {
                    let extimg = match &multitrack.cover {
                        Some(cover) => {
                            let file_name = cover_playlist_image(cover);
                            let multitrack_permalink = &multitrack.permalink;
                            let url = file_url(base_url, format!("{multitrack_permalink}/{file_name}"));
                            format!("#EXTIMG:{url}")
                        }
                        None => {
                            String::new()
                        }
                    };

                    let multitrack_title = &multitrack.title;

                    let r_tracks = generate_tracks(
                        base_url,
                        site,
                        &multitrack.public_tracks_in_track_order()
                    );

                    let content = formatdoc!(r#"
                        {extimg}
                        #EXTALB:{multitrack_title}
                        {r_tracks}
                    "#);

                    Some(content)
                }
                ProcRelease::Track(track) => {
                    if let Some(r_track) = generate_track(
                        base_url,
                        site,
                        track
                    ) {
                        let extimg = match &track.cover {
                            Some(cover) => {
                                let file_name = cover_playlist_image(cover);
                                let track_permalink = &track.permalink;
                                let url = file_url(base_url, format!("{track_permalink}/{file_name}"));
                                format!("#EXTIMG:{url}")
                            }
                            None => {
                                String::new()
                            }
                        };

                        let track_title = &track.title;

                        let content = formatdoc!(r#"
                            {extimg}
                            #EXTALB:{track_title}
                            {r_track}
                        "#);

                        Some(content)
                    } else {
                        None
                    }
                }
            }

        })
        .collect::<Vec<String>>()
        .join("\n")
}

/// Generate M3U playlist content just for a single track, to be used as a
/// reusable function for generating playlists.
pub fn generate_track(
    base_url: &SiteUrl,
    site: &ProcSite,
    track: &ProcTrack
) -> Option<String> {
    if let Some(track_audio) = &track.audio {
        if !track_audio.streamable {
            // An M3U entry without (streamable) audio probably makes no
            // sense, given it's a protocol meant for direct playback rather
            // than "reading" purposes
            return None;
        }

        let artists = track.artists.join(", ");

        let track_title = &track.title;
        let title = match &track.number {
            Some(number) => {
                if let Some(display_number) = &number.display {
                    format!("{artists} – {display_number} {track_title}")
                } else {
                    format!("{artists} – {track_title}")
                }
            }
            None => format!("{artists} – {track_title}")
        };

        let duration_seconds_floored = track_audio.duration as usize;

        let extinf = format!("#EXTINF:{duration_seconds_floored}, {title}");

        // TODO: (Re-)ensure that this is really the *primary* format
        // (After refactoring we have lost explicit differentiation for
        // that). Possibly some "order/priority" property on AudioAsset
        // (can also be used for downloads then?) (Or the order just
        // implcitly defines priority - but then what about
        // stream/download formats being mixed? ... follow up)
        let primary_streaming_asset = track_audio.assets
            .iter()
            .find(|audio_asset| audio_asset.stream)
            .unwrap();

        let format_dir = &primary_streaming_asset.key;
        let format_extension = primary_streaming_asset.extension();

        let asset_basename = &track.asset_basename;
        let track_filename = format!("{asset_basename}.{format_extension}");

        let track_hash = hash_with_salt(&site.url_salt, |hasher| {
            track.permalink.hash(hasher);
            format_dir.hash(hasher);
            track_filename.hash(hasher);
        });

        let track_filename_urlencoded = urlencoding::encode(&track_filename);
        let track_permalink = &track.permalink;
        let track_url = file_url(
            base_url,
            format!("{track_permalink}/{format_dir}/{track_hash}/{track_filename_urlencoded}")
        );

        Some(format!("{extinf}\n{track_url}"))
    } else {
        None
    }
}

/// Generate M3U playlist content for multiple tracks, to be used as a
/// reusable function for generating either a playlist for a release or for
/// an entire catalog (multiple releases).
pub fn generate_tracks(
    base_url: &SiteUrl,
    site: &ProcSite,
    tracks: &[ProcTrack]
) -> String {
    tracks
        .iter()
        .filter_map(|track| {
            generate_track(
                base_url,
                site,
                track
            )
        })
        .collect::<Vec<String>>()
        .join("\n")
}
