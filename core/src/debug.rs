// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use crate::{
    Artist,
    DownloadAccess,
    ReleaseRef,
    Site
};

fn format_artist(artist: &Artist) -> String {
    if let Some(link) = artist.external_page() {
        format!("{} (External page: {})", artist.name(), link)
    } else {
        let name = artist.name();
        let permalink  = artist.manifest.locals.permalink
            .value()
            .map(|fallible_permalink| fallible_permalink.value.as_str())
            .unwrap_or("None");

        format!("{name} (Permalink: {permalink})")
    }
}

/// Prints debug information, e.g. to gain an understanding of how the files
/// and folders in the site directory map to faircamp's internally generated
/// data model.
pub fn debug_site(site: &Site) {
    let artists = site.artists_ref();

    let r_artists = match artists.is_empty() {
        true => String::from("Empty"),
        false => artists
            .iter()
            .map(|artist| format!("\n- {}", format_artist(artist)))
            .collect::<Vec<String>>()
            .join("")
    };

    let r_feature_support_artists = if site.feature_support_artists {
        "Enabled"
    } else {
        "Disabled"
    };

    let r_label_mode = if site.label_mode{
        "Enabled"
    } else {
        "Disabled"
    };

    let releases_ref = site.releases_ref();

    let r_releases = match releases_ref.is_empty() {
        true => String::from("Empty"),
        false => releases_ref
            .iter()
            .map(|release| {
                match release {
                    ReleaseRef::Multitrack(multitrack) => {
                        let r_download_access = match &multitrack.download_access() {
                            DownloadAccess::Code => String::from("Code"),
                            DownloadAccess::Disabled => String::from("Disabled"),
                            DownloadAccess::External { link } => format!("External ({link})"),
                            DownloadAccess::Free => String::from("Free"),
                            DownloadAccess::Paycurtain => String::from("Paycurtain")
                        };

                        let r_multitrack_formats = format!("({} multitrack formats)", multitrack.download_formats().len());
                        // TODO: Somewhere restore "{} track formats" track.download_formats.len() information (Enumerate tracks probably!)

                        let (main_artists, support_artists) = multitrack.artists(site);

                        let r_main_artists = match main_artists.is_empty() {
                            true => String::from("Empty"),
                            false => main_artists.join(", ")
                        };
                        let r_support_artists = match support_artists.is_empty() {
                            true => String::from("Empty"),
                            false => support_artists.join(", ")
                        };

                        let title = multitrack.title();

                        format!("\n- Title: {title}\n  Main Artists: {r_main_artists}\n  Support Artists: {r_support_artists}\n  Downloads: {r_download_access}\n Download Formats: {r_multitrack_formats}", )
                    }
                    ReleaseRef::Track(track) => {
                        let r_download_access = match track.download_access() {
                            DownloadAccess::Code => String::from("Code"),
                            DownloadAccess::Disabled => String::from("Disabled"),
                            DownloadAccess::External { link } => format!("External ({link})"),
                            DownloadAccess::Free => String::from("Free"),
                            DownloadAccess::Paycurtain => String::from("Paycurtain")
                        };

                        let r_track_formats = format!("({} track formats)", track.download_formats().len());

                        let artists = track.artists(site);

                        let r_artists = match artists.is_empty() {
                            true => String::from("Empty"),
                            false => artists.join(", ")
                        };

                        let title = track.title();

                        format!("\n- Title: {title}\n  Artists: {r_artists}\n  Downloads: {r_download_access}\n Download Formats: {r_track_formats}", )
                    }
                }
            })
            .collect::<Vec<String>>()
            .join("")
    };

    let output = formatdoc!(r#"
        Label mode: {r_label_mode}
        Feature support artists: {r_feature_support_artists}

        Artists: {r_artists}

        Releases: {r_releases}

    "#);

    println!("{output}");
}
