// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_core::{
    ProcArtist,
    ProcCatalog,
    ProcMultitrack,
    ProcRelease,
    ProcSite,
    ProcTrack
};
use faircamp_util::ffs;
use faircamp_util::{
    js_escape_inside_single_quoted_string,
    url_safe_hash_base64
};

use crate::Build;
use crate::paths::{
    artist_image_320_target_filename,
    artist_page_prefix,
    catalog_page_prefix,
    cover_image_160_target_filename,
    multitrack_page_prefix,
    track_page_prefix
};

use super::scope_js;

const BROWSER_JS: &str = include_str!(env!("FAIRCAMP_BROWSER_JS"));
const BROWSER_JS_FILENAME: &str = "browser.js";

fn artist_js_object(artist: &ProcArtist) -> String {
    let mut artist_props = Vec::new();

    if !artist.aliases.is_empty() {
        let aliases = artist.aliases
            .iter()
            .map(|alias| {
                let alias_escaped = js_escape_inside_single_quoted_string(alias);
                format!("'{alias_escaped}'")
            })
            .collect::<Vec<String>>()
            .join(",");

        artist_props.push(format!("aliases:[{aliases}]"));
    }

    if let Some(url) = &artist.external_page {
        artist_props.push(format!("externalPage:'{url}'"));
    }

    if let Some(artist_image) = &artist.image {
        let artist_permalink = &artist.permalink;
        let target_filename = artist_image_320_target_filename(artist_image);
        artist_props.push(format!("imagePath:'{artist_permalink}/{target_filename}'"));
    }

    let artist_name_escaped = js_escape_inside_single_quoted_string(&artist.name);
    artist_props.push(format!("name:'{artist_name_escaped}'"));

    if artist.external_page.is_none() {
        let artist_page_prefix = artist_page_prefix(artist);
        artist_props.push(format!("pagePrefix:'{artist_page_prefix}'"));
    }

    let artist_props_joined = artist_props.join(",");
    format!("{{{artist_props_joined}}}")
}

fn catalog_js_object(catalog: &ProcCatalog) -> String {
    let mut catalog_props = Vec::new();

    if let Some(url) = &catalog.external_page {
        catalog_props.push(format!("externalPage:'{url}'"));
    }

    if let Some(catalog_image) = &catalog.image {
        let catalog_permalink = &catalog.permalink;
        let target_filename = artist_image_320_target_filename(catalog_image);
        catalog_props.push(format!("imagePath:'{catalog_permalink}/{target_filename}'"));
    }

    if catalog.external_page.is_none() {
        let catalog_page_prefix = catalog_page_prefix(catalog);
        catalog_props.push(format!("pagePrefix:'{catalog_page_prefix}'"));
    }

    let catalog_title_escaped = js_escape_inside_single_quoted_string(&catalog.title);
    catalog_props.push(format!("title:'{catalog_title_escaped}'"));

    let catalog_props_joined = catalog_props.join(",");
    format!("{{{catalog_props_joined}}}")
}

pub fn generate_browser_js(
    build: &mut Build,
    site: &ProcSite,
) -> Result<(), ffs::Error> {
    let artists = site.featured_artists_in_alphabetical_order()
        .iter()
        .map(|artist| artist_js_object(artist))
        .collect::<Vec<_>>()
        .join(",");

    let catalogs = site.featured_catalogs_in_alphabetical_order()
        .iter()
        .map(|catalog| catalog_js_object(catalog))
        .collect::<Vec<_>>()
        .join(",");

    let releases = site.featured_releases_in_release_order()
        .iter()
        .map(|release| {
            match release {
                ProcRelease::Multitrack(multitrack) => multitrack_js_object(multitrack, site),
                ProcRelease::Track(track) => track_js_object(site, track)
            }
        })
        .collect::<Vec<String>>()
        .join(",");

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
            xxxAndOthers: (xxx,othersLinkAttributes) => '{t_xxx_and_others}'.replace('{{xxx}}',xxx).replace('{{others_link_attributes}}',othersLinkAttributes)
        }};
        const ARTISTS = [{artists}];
        const CATALOGS = [{catalogs}];
        const RELEASES = [{releases}];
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

    if site.artist_attribution {
        let artists = multitrack.artists
            .iter()
            .map(|artist| {
                let artist_escaped = js_escape_inside_single_quoted_string(artist);
                format!("'{artist_escaped}'")
            })
            .collect::<Vec<String>>()
            .join(",");

        multitrack_props.push(format!("artists:[{artists}]"));
    }

    if let Some(url) = &multitrack.external_page {
        multitrack_props.push(format!("externalPage:'{url}'"));
    }

    if let Some(cover_image) = &multitrack.cover {
        let multitrack_permalink = &multitrack.permalink;
        let target_filename = cover_image_160_target_filename(cover_image);
        multitrack_props.push(format!("coverPath:'{multitrack_permalink}/{target_filename}'"));
    }

    multitrack_props.push(format!("multitrack:true"));

    if multitrack.external_page.is_none() {
        let multitrack_page_prefix = multitrack_page_prefix(multitrack);
        multitrack_props.push(format!("pagePrefix:'{multitrack_page_prefix}'"));
    }

    let multitrack_title_escaped = js_escape_inside_single_quoted_string(&multitrack.title);
    multitrack_props.push(format!("title:'{multitrack_title_escaped}'"));

    let tracks = multitrack.featured_tracks_in_track_order()
        .iter()
        .map(|track| track_js_object(site, track))
        .collect::<Vec<String>>()
        .join(",");

    multitrack_props.push(format!("tracks:[{tracks}]"));

    let multitrack_props_joined = multitrack_props.join(",");
    format!("{{{multitrack_props_joined}}}")
}

fn track_js_object(
    site: &ProcSite,
    track: &ProcTrack
) -> String {
    let mut track_props = Vec::new();

    if site.artist_attribution {
        let artists = track.artists
            .iter()
            .map(|artist| {
                let artist_escaped = js_escape_inside_single_quoted_string(artist);
                format!("'{artist_escaped}'")
            })
            .collect::<Vec<String>>()
            .join(",");

        track_props.push(format!("artists:[{artists}]"));
    }

    if let Some(url) = &track.external_page {
        track_props.push(format!("externalPage:'{url}'"));
    }

    if let Some(cover_image) = &track.cover {
        let track_permalink = &track.permalink;
        let target_filename = cover_image_160_target_filename(cover_image);
        track_props.push(format!("coverPath:'{track_permalink}/{target_filename}'"));
    }

    if let Some(number) = &track.number {
        let track_number_formatted = number.formatted.as_str();

        if !track_number_formatted.is_empty() {
            track_props.push(format!("number:'{track_number_formatted}'"));
        }
    }

    if track.external_page.is_none() {
        let track_page_prefix = track_page_prefix(track);
        track_props.push(format!("pagePrefix:'{track_page_prefix}'"));
    }

    let track_title_escaped = js_escape_inside_single_quoted_string(&track.title);
    track_props.push(format!("title:'{track_title_escaped}'"));

    let track_props_joined = track_props.join(",");
    format!("{{{track_props_joined}}}")
}
