// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_core::{
    ProcArtist,
    ProcMultitrack,
    ProcReleaseRef,
    ProcSite,
    ProcTrack,
    SortDirection
};
use faircamp_util::ffs;
use faircamp_util::{
    js_escape_inside_single_quoted_string,
    url_safe_hash_base64
};

use crate::Build;
use crate::paths::{
    artist_image_target_filename,
    cover_image_160_target_filename,
    multitrack_page_prefix,
    track_page_prefix
};

use super::scope_js;

const BROWSER_JS: &str = include_str!(env!("FAIRCAMP_BROWSER_JS"));
const BROWSER_JS_FILENAME: &str = "browser.js";

/// Whether a track stands on its own or is contained in a multitrack
enum TrackContext {
    Multitrack,
    Standalone
}

fn artist_js_object(artist: &ProcArtist) -> String {
    let mut artist_props = Vec::new();

    if !artist.aliases.is_empty() {
        let aliases_joined = artist.aliases
            .iter()
            .map(|alias| format!("'{alias}'"))
            .collect::<Vec<String>>()
            .join(",");

        artist_props.push(format!("aliases:[{aliases_joined}]"));
    }

    if let Some(url) = &artist.external_page {
        artist_props.push(format!("externalPage:'{url}'"));
    }

    if let Some(artist_image) = &artist.image {
        let src = artist_image_target_filename(&artist_image.fixed_max_320, &artist_image.content_hash);
        artist_props.push(format!("image:'{src}'"));
    }

    let artist_name_escaped = js_escape_inside_single_quoted_string(&artist.name);
    artist_props.push(format!("name:'{artist_name_escaped}'"));

    // Client-side we construct the final artist image url by concatenating
    // the url + image props, therefore if there is an artist image we need the
    // page url too. If there is no external page, we need it as well.
    if artist.image.is_some() || artist.external_page.is_none() {
        let artist_permalink = &artist.permalink;
        artist_props.push(format!("url:'{artist_permalink}/'"));
    }

    let artist_props_joined = artist_props.join(",");
    format!("{{{artist_props_joined}}}")
}

pub fn generate_browser_js(
    build: &mut Build,
    site: &ProcSite,
) -> Result<(), ffs::Error> {
    let mut releases_asc_by_date = site.public_releases();

    releases_asc_by_date.sort_by(|release_a, release_b| {
        ProcReleaseRef::cmp_latest_release_date(
            release_a,
            release_b,
            SortDirection::Asc
        )
    });

    let r_releases = releases_asc_by_date
        .iter()
        .map(|release| {
            match release {
                ProcReleaseRef::Multitrack(multitrack) => {
                    multitrack_js_object(multitrack, site)
                }
                ProcReleaseRef::Track(track) => {
                    track_js_object(site, track, TrackContext::Standalone)
                }
            }
        })
        .collect::<Vec<String>>()
        .join(",");

    let artists = {
        let mut artists = Vec::new();

        let mut public_artists_asc_by_name = site.public_artists();

        public_artists_asc_by_name.sort_by(|artist_a, artist_b| {
            // TODO: Use proper icu/unicode-based collation, (or for instance
            // the `caseless` crate).
            let a_name_lowercase = artist_a.name.to_lowercase();
            let b_name_lowercase = artist_b.name.to_lowercase();

            a_name_lowercase.cmp(&b_name_lowercase)
        });

        for artist in public_artists_asc_by_name {
            if artist.searchable && (artist.local_page || artist.external_page.is_some()) {
                let artist_js = artist_js_object(artist);
                artists.push(artist_js);
            }
        }

        artists.join(",")
    };

    let translations = &build.locale.translations;

    let t_nothing_found_for_xxx = js_escape_inside_single_quoted_string(&translations.nothing_found_for_xxx);
    let t_showing_featured_items = &translations.showing_featured_items;
    let t_showing_xxx_results_for_xxx = js_escape_inside_single_quoted_string(&translations.showing_xxx_results_for_xxx);
    let t_xxx_and_others = &translations.xxx_and_others;

    let mut js = formatdoc!(r#"
        const BROWSER_JS_T = {{
            nothingFoundForXxx: query => '{t_nothing_found_for_xxx}'.replace('{{query}}',query),
            showingFeaturedItems: '{t_showing_featured_items}',
            showingXxxResultsForXxx: (count,query) => '{t_showing_xxx_results_for_xxx}'.replace('{{count}}',count).replace('{{query}}',query),
            xxxAndOthers: (xxx,othersLink) => '{t_xxx_and_others}'.replace('{{xxx}}',xxx).replace('{{others_link}}',othersLink)
        }};
        const ARTISTS = [{artists}];
        const RELEASES = [{r_releases}];
    "#);

    js.push_str(BROWSER_JS);

    build.asset_hashes.browser_js = Some(url_safe_hash_base64(&js));

    ffs::write(
        build.dir.join(BROWSER_JS_FILENAME),
        scope_js(js)
    )?;

    build.reserve_filename(BROWSER_JS_FILENAME);

    Ok(())
}

fn multitrack_js_object(
    multitrack: &ProcMultitrack,
    site: &ProcSite
) -> String {
    let mut multitrack_props = Vec::new();

    // TODO: Transition to replacement property for label mode (`search.show_artists`?)
    if site.label_mode {
        let artists_joined = multitrack.main_artists
            .iter()
            .map(|artist| format!("'{artist}'"))
            .collect::<Vec<String>>()
            .join(",");

        multitrack_props.push(format!("artists:[{artists_joined}]"));
    }

    if let Some(cover_image) = &multitrack.cover {
        let multitrack_permalink = &multitrack.permalink;
        let target_filename = cover_image_160_target_filename(cover_image);
        multitrack_props.push(format!("coverPath:'{multitrack_permalink}/{target_filename}'"));
    }

    multitrack_props.push(format!("multitrack:true"));

    let multitrack_page_prefix = multitrack_page_prefix(multitrack);
    multitrack_props.push(format!("pagePrefix:'{multitrack_page_prefix}'"));

    let multitrack_title_escaped = js_escape_inside_single_quoted_string(&multitrack.title);
    multitrack_props.push(format!("title:'{multitrack_title_escaped}'"));

    let tracks = multitrack.tracks
        .iter()
        .map(|track| {
            track_js_object(site, track, TrackContext::Multitrack)
        })
        .collect::<Vec<String>>()
        .join(",");

    multitrack_props.push(format!("tracks:[{tracks}]"));

    let multitrack_props_joined = multitrack_props.join(",");
    format!("{{{multitrack_props_joined}}}")
}

fn track_js_object(
    site: &ProcSite,
    track: &ProcTrack,
    track_context: TrackContext
) -> String {
    let mut track_props = Vec::new();

    // TODO: Transition to replacement property for label mode (`search.show_artists`?)
    if site.label_mode {
        let artists_joined = track.artists
            .iter()
            .map(|artist| format!("'{artist}'"))
            .collect::<Vec<String>>()
            .join(",");

        track_props.push(format!("artists:[{artists_joined}]"));
    }

    if let Some(cover_image) = &track.cover {
        let track_permalink = &track.permalink;
        let target_filename = cover_image_160_target_filename(cover_image);
        track_props.push(format!("coverPath:'{track_permalink}/{target_filename}'"));
    }

    if matches!(track_context, TrackContext::Multitrack) {
        let track_number_formatted = &track.number_formatted;
        track_props.push(format!("number:'{track_number_formatted}'"));
    }

    let track_page_prefix = track_page_prefix(track);
    track_props.push(format!("pagePrefix:'{track_page_prefix}'"));

    let track_title_escaped = js_escape_inside_single_quoted_string(&track.title);
    track_props.push(format!("title:'{track_title_escaped}'"));

    let track_props_joined = track_props.join(",");
    format!("{{{track_props_joined}}}")
}
