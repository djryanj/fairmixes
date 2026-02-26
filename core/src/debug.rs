// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use crate::{
    Artist,
    Catalog,
    DownloadAccess,
    FlatReleaseRef
};

fn format_artist(artist: &Artist) -> String {
    if let Some(link) = &artist.external_page {
        format!("{} (External page: {})", artist.name(), link)
    } else {
        format!("{} (Permalink: {})", artist.name(), artist.permalink.as_ref().map(|permalink| permalink.value.as_str()).unwrap_or("None"))
    }
}

/// Prints debug information, e.g. to gain an understanding of how the catalog
/// files map to faircamp's internally generated data model.
pub fn debug_catalog(catalog: &Catalog) {
    let artists = catalog.artists_ref();

    let r_artists = match artists.is_empty() {
        true => String::from("Empty"),
        false => artists
            .iter()
            .map(|artist| format!("\n- {}", format_artist(artist)))
            .collect::<Vec<String>>()
            .join("")
    };

    let r_feature_support_artists = if catalog.feature_support_artists {
        "Enabled"
    } else {
        "Disabled"
    };

    let r_label_mode = if catalog.label_mode{
        "Enabled"
    } else {
        "Disabled"
    };

    let releases_ref = catalog.releases_ref();

    let r_releases = match releases_ref.is_empty() {
        true => String::from("Empty"),
        false => releases_ref
            .iter()
            .map(|flat_release| {
                match flat_release {
                    FlatReleaseRef::Multitrack(release) => {
                        let r_download_access = match &release.release_download_access.resolved() {
                            DownloadAccess::Code => String::from("Code"),
                            DownloadAccess::Disabled => String::from("Disabled"),
                            DownloadAccess::External { link } => format!("External ({link})"),
                            DownloadAccess::Free => String::from("Free"),
                            DownloadAccess::Paycurtain => String::from("Paycurtain")
                        };

                        let r_release_formats = format!("({} release formats)", release.release_download_formats.resolved().len());
                        // TODO: Somewhere restore "{} track formats" track.download_formats.len() information (Enumerate tracks probably!)

                        let (main_artists, support_artists) = release.artists(catalog);

                        let r_main_artists = match main_artists.is_empty() {
                            true => String::from("Empty"),
                            false => main_artists.join(", ")
                        };
                        let r_support_artists = match support_artists.is_empty() {
                            true => String::from("Empty"),
                            false => support_artists.join(", ")
                        };

                        let title = release.title();

                        format!("\n- Title: {title}\n  Main Artists: {r_main_artists}\n  Support Artists: {r_support_artists}\n  Downloads: {r_download_access}\n Download Formats: {r_release_formats}", )
                    }
                    FlatReleaseRef::Track(track) => {
                        let r_download_access = match &track.download_access.resolved() {
                            DownloadAccess::Code => String::from("Code"),
                            DownloadAccess::Disabled => String::from("Disabled"),
                            DownloadAccess::External { link } => format!("External ({link})"),
                            DownloadAccess::Free => String::from("Free"),
                            DownloadAccess::Paycurtain => String::from("Paycurtain")
                        };

                        let r_track_formats = format!("({} track formats)", track.download_formats.resolved().len());

                        let artists = track.artists(catalog);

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
