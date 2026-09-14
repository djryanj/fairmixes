// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use crate::{
    Artist,
    Context,
    DownloadAccess,
    ReleaseRef,
    Site
};

fn format_artist(artist: &Artist) -> String {
    if let Some(link) = artist.external_page() {
        format!("{} (External page: {})", artist.name(), link)
    } else {
        let name = artist.name();
        let permalink  = artist.manifest.settings.permalink
            .value()
            .map(|fallible_permalink| fallible_permalink.value.as_str())
            .unwrap_or("None");

        format!("{name} (Permalink: {permalink})")
    }
}

/// Prints debug information, e.g. to gain an understanding of how the files
/// and folders in the site directory map to faircamp's internally generated
/// data model.
pub fn debug_site(context: &Context, site: &Site) {
    let artists = site.artists();

    let r_artists = match artists.is_empty() {
        true => String::from("Empty"),
        false => artists
            .iter()
            .map(|artist| format!("\n- {}", format_artist(artist)))
            .collect::<Vec<String>>()
            .join("")
    };

    let releases = site.releases();

    let r_releases = match releases.is_empty() {
        true => String::from("Empty"),
        false => releases
            .iter()
            .map(|release| {
                match release {
                    ReleaseRef::Multitrack(multitrack) => {
                        let r_download_access = match multitrack.download_access() {
                            DownloadAccess::Code => "Code",
                            DownloadAccess::Disabled => "Disabled",
                            DownloadAccess::External => "External",
                            DownloadAccess::Free => "Free",
                            DownloadAccess::Paycurtain => "Paycurtain"
                        };

                        let r_multitrack_formats = format!("({} multitrack formats)", multitrack.download_formats().len());
                        // TODO: Somewhere restore "{} track formats" track.download_formats.len() information (Enumerate tracks probably!)

                        let artists = multitrack.artists(site);

                        let r_artists = match artists.is_empty() {
                            true => String::from("Empty"),
                            false => artists.join(", ")
                        };

                        let title = multitrack.title();

                        format!("\n- Title: {title}\n  Artists: {r_artists}\n  Downloads: {r_download_access}\n Download Formats: {r_multitrack_formats}", )
                    }
                    ReleaseRef::Track(track) => {
                        let r_download_access = match track.download_access() {
                            DownloadAccess::Code => "Code",
                            DownloadAccess::Disabled => "Disabled",
                            DownloadAccess::External => "External",
                            DownloadAccess::Free => "Free",
                            DownloadAccess::Paycurtain => "Paycurtain"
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

    let ffmpeg = match &context.ffmpeg {
        Some(ffmpeg) => {
            let version = ffmpeg.version
                .as_deref()
                .unwrap_or("unidentified version");

            if ffmpeg.bundled {
                let executable_display = ffmpeg.executable.display();
                format!("Bundled binary ({version}) at {executable_display}")
            } else {
                format!("System-wide installation ({version})")
            }
        }
        None => String::from("Not found")
    };

    let output = formatdoc!(r#"
        Artists: {r_artists}
        Releases: {r_releases}
        FFmpeg: {ffmpeg}
    "#);

    println!("{output}");
}
