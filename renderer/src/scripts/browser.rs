// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;

use indoc::formatdoc;

use faircamp_core::{
    ProcArtist,
    ProcCatalog,
    ProcFlatReleaseRef,
    ProcRelease,
    ProcTrack,
    SortDirection
};
use faircamp_util::url_safe_hash_base64;

use crate::Build;
use crate::paths::{
    artist_image_target_filename,
    cover_image_160_target_filename,
    release_page_prefix,
    track_page_prefix
};

use super::js_escape_inside_single_quoted_string;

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
    catalog: &ProcCatalog,
) {
    let mut releases_asc_by_date = catalog.public_releases();

    releases_asc_by_date.sort_by(|flat_release_a, flat_release_b| {
        ProcFlatReleaseRef::cmp_latest_release_date(
            flat_release_a,
            flat_release_b,
            SortDirection::Asc
        )
    });

    let r_releases = releases_asc_by_date
        .iter()
        .map(|flat_release| {
            match flat_release {
                ProcFlatReleaseRef::Multitrack(release) => {
                    multitrack_js_object(catalog, release)
                }
                ProcFlatReleaseRef::Track(track) => {
                    track_js_object(catalog, track, TrackContext::Standalone)
                }
            }
        })
        .collect::<Vec<String>>()
        .join(",");

    let artists = {
        let mut artists = Vec::new();

        let mut public_artists_asc_by_name = catalog.public_artists();

        public_artists_asc_by_name.sort_by(|artist_a, artist_b| {
            // TODO: Use proper icu/unicode-based collation, (or for instance
            // the `caseless` crate).
            let a_name_lowercase = artist_a.name.to_lowercase();
            let b_name_lowercase = artist_b.name.to_lowercase();

            a_name_lowercase.cmp(&b_name_lowercase)
        });

        for artist in public_artists_asc_by_name {
            if artist.searchable && (artist.internal_page || artist.external_page.is_some()) {
                let artist_js = artist_js_object(artist);
                artists.push(artist_js);
            }
        }

        artists.join(",")
    };

    let t_nothing_found_for_xxx = js_escape_inside_single_quoted_string(&build.locale.translations.nothing_found_for_xxx);
    let t_showing_featured_items = &build.locale.translations.showing_featured_items;
    let t_showing_xxx_results_for_xxx = js_escape_inside_single_quoted_string(&build.locale.translations.showing_xxx_results_for_xxx);
    let t_xxx_and_others = &build.locale.translations.xxx_and_others;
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

    fs::write(
        build.dir.join(BROWSER_JS_FILENAME),
        js
    ).unwrap();

    build.reserve_filename(BROWSER_JS_FILENAME);
}

fn multitrack_js_object(
    catalog: &ProcCatalog,
    release: &ProcRelease
) -> String {
    let mut release_props = Vec::new();

    // TODO: Transition to replacement property for label mode (`search.show_artists`?)
    if catalog.label_mode {
        let artists_joined = release.main_artists
            .iter()
            .map(|artist| format!("'{artist}'"))
            .collect::<Vec<String>>()
            .join(",");

        release_props.push(format!("artists:[{artists_joined}]"));
    }

    if let Some(cover_image) = &release.cover {
        let release_permalink = &release.permalink;
        let target_filename = cover_image_160_target_filename(cover_image);
        release_props.push(format!("coverPath:'{release_permalink}/{target_filename}'"));
    }

    release_props.push(format!("multitrack:true"));

    let release_page_prefix = release_page_prefix(release);
    release_props.push(format!("pagePrefix:'{release_page_prefix}'"));

    let release_title_escaped = js_escape_inside_single_quoted_string(&release.title);
    release_props.push(format!("title:'{release_title_escaped}'"));

    let tracks = release.tracks
        .iter()
        .map(|track| {
            track_js_object(catalog, track, TrackContext::Multitrack)
        })
        .collect::<Vec<String>>()
        .join(",");

    release_props.push(format!("tracks:[{tracks}]"));

    let release_props_joined = release_props.join(",");
    format!("{{{release_props_joined}}}")
}

fn track_js_object(
    catalog: &ProcCatalog,
    track: &ProcTrack,
    track_context: TrackContext
) -> String {
    let mut track_props = Vec::new();

    // TODO: Transition to replacement property for label mode (`search.show_artists`?)
    if catalog.label_mode {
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
