// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;

use indoc::formatdoc;

use faircamp_core::{
    ProcAudioAsset,
    ProcAudioFormat,
    ProcMultitrack,
    ProcSite,
    ProcTrack,
    SortDirection
};
use faircamp_util::{hash_with_salt, html_escape_outside_attribute};

use crate::{
    Build,
    Layout,
    Prefix,
    RelatedFeeds,
    RootPrefix,
    TrackPrefix
};
use crate::download_format_description;
use crate::paths::{
    cover_image_target_filename,
    index_suffix
};
use crate::widgets::{compact_track_identifier, download_entry};

/// The download page itself, providing direct links to the (zip) archive
/// files and/or individual tracks download links.
pub fn track_download_html(
    build: &Build,
    multitrack: Option<&ProcMultitrack>,
    site: &ProcSite,
    track: &ProcTrack
) -> String {
    let index_suffix = index_suffix(site);

    // The nesting depth is constant, although the path might be different, e.g.:
    // - example.com/track/download/code/ (for download code protected downloads)
    // - example.com/track/download/hash/ (for downloads that are free or behind a paycurtain)
    let root_prefix = RootPrefix::new("../../../");
    let track_prefix = TrackPrefix::new("../../");

    let translations = &build.locale.translations;

    let mut layout = Layout::new();

    layout.no_indexing();

    let download_hints;
    let track_downloads;

    if let Some(track_audio) = &track.audio {
        let mut track_downloads_sorted = track_audio.assets
            .iter()
            .filter(|audio_asset| audio_asset.download)
            .collect::<Vec<&ProcAudioAsset>>();

        if track_downloads_sorted.is_empty() {
            download_hints = String::new();
            track_downloads = String::new();
        } else {
            track_downloads_sorted.sort_by(|a, b|
                ProcAudioFormat::cmp_download_rank(
                    &a.format,
                    &b.format,
                    SortDirection::Asc
                )
            );

            let formats = track_downloads_sorted
                .iter()
                .map(|audio_asset| &audio_asset.format)
                .collect::<Vec<&ProcAudioFormat>>();

            let t_recommended_format =  &translations.recommended_format;
            download_hints = ProcAudioFormat::with_recommendation(&formats)
                .into_iter()
                .map(|(format, recommended)| {
                    let description = download_format_description(format, translations);
                    let user_label = format.user_label();

                    let recommendation = if recommended {
                        format!(" ({t_recommended_format})")
                    } else {
                        String::new()
                    };

                    formatdoc!("
                        <div>
                            {user_label}: <span>{description}{recommendation}</span>
                        </div>
                    ")
                })
                .collect::<Vec<String>>()
                .join("\n");

            let track_download_columns = track_downloads_sorted
                .iter()
                .map(|audio_asset| {
                    let asset_basename = &track.asset_basename;
                    let extension = audio_asset.extension();
                    let track_filename = format!("{asset_basename}.{extension}");

                    let track_hash = hash_with_salt(&site.url_salt, |hasher| {
                        track.permalink.hash(hasher);
                        audio_asset.key.hash(hasher);
                        track_filename.hash(hasher);
                    });

                    let format_dir = &audio_asset.key;
                    let track_filename_urlencoded = urlencoding::encode(&track_filename);

                    download_entry(
                        format!("{track_prefix}{format_dir}/{track_hash}/{track_filename_urlencoded}"),
                        &audio_asset.format.user_label(),
                        audio_asset.size
                    )
                })
                .collect::<Vec<String>>()
                .join("");

            let track_number = track.number
                .as_ref()
                .and_then(|number| number.display.as_deref())
                .map(|display_number| {
                    format!(r#"<span class="number">{display_number}</span>"#)
                })
                .unwrap_or_else(|| String::new());

            let track_title_escaped = html_escape_outside_attribute(&track.title);

            track_downloads = formatdoc!(r#"
                <div class="download_group">
                    {track_number} {track_title_escaped}
                </div>

                <div class="download_formats">
                    {track_download_columns}
                </div>
            "#);
        }
    } else {
        download_hints = String::new();
        track_downloads = String::new();
    }

    let track_link = if track.homepage {
        format!("../../..{index_suffix}")
    } else {
        format!("../..{index_suffix}")
    };

    let r_compact_track_identifier = compact_track_identifier(
        build,
        index_suffix,
        multitrack,
        root_prefix,
        site,
        track,
        &track_link,
        track_prefix
    );

    let extra_downloads = if track.cover.is_some() ||
        multitrack.is_some_and(|multitrack| multitrack.cover.is_some()) ||
        (track.extra_downloads.separate() && !track.extras.is_empty())
    {
        let cover_entry = if let Some(cover) = &track.cover {
            let largest_cover_asset = cover.largest();
            let filename = cover_image_target_filename(largest_cover_asset, &cover.content_hash);

            download_entry(
                format!("{track_prefix}{filename}"),
                &translations.cover_image,
                largest_cover_asset.size
            )
        } else if let Some(multitrack) = multitrack {
            if let Some(cover) = &multitrack.cover {
                let multitrack_permalink = &multitrack.permalink;
                let largest_cover_asset = cover.largest();
                let filename = cover_image_target_filename(largest_cover_asset, &cover.content_hash);

                download_entry(
                    format!("{root_prefix}{multitrack_permalink}/{filename}"),
                    &translations.cover_image,
                    largest_cover_asset.size
                )
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        let extra_entries = if track.extra_downloads.separate() && !track.extras.is_empty() {
            track.extras
                .iter()
                .map(|extra| {
                    let extra_hash = hash_with_salt(&site.url_salt, |hasher| {
                        track.permalink.hash(hasher);
                        "extras".hash(hasher);
                        extra.sanitized_filename.hash(hasher);
                    });

                    let extra_filename_urlencoded = urlencoding::encode(&extra.sanitized_filename);

                    download_entry(
                        format!("{track_prefix}extras/{extra_hash}/{extra_filename_urlencoded}"),
                        &extra.sanitized_filename,
                        extra.size
                    )
                })
                .collect::<Vec<String>>()
                .join("")
        } else {
            String::new()
        };

        let extras_label = track.extras_label
            .as_deref()
            .unwrap_or(*translations.extras);

        let e_extras_label = html_escape_outside_attribute(extras_label);

        // TODO: The cover_entry should probably be moved outside of the "extras"
        // section (and be its own thing), because extras_label could now refer
        // solely to stuff that does not include the cover (e.g. "Lyrics")
        formatdoc!(
            r#"
                <div class="download_group">{e_extras_label}</div>

                <div class="download_formats" style="margin-bottom: 1rem;">
                    {cover_entry}
                    {extra_entries}
                </div>
            "#
        )
    } else {
        String::new()
    };

    let t_downloads = &translations.downloads;
    let body = formatdoc!(r##"
        <div class="page">
            <div class="page_center">
                <div style="max-width: 28rem;">
                    <h1>{t_downloads}</h1>

                    {r_compact_track_identifier}
                    {track_downloads}
                    {extra_downloads}

                    <div class="download_hints" id="hints">
                        {download_hints}
                    </div>
                </div>
            </div>
        </div>
    "##);

    if let Some(multitrack) = multitrack {
        let multitrack_permalink = &multitrack.permalink;
        let multitrack_link = format!("{root_prefix}{multitrack_permalink}{index_suffix}");
        let multitrack_title_escaped = html_escape_outside_attribute(&multitrack.title);
        layout.add_breadcrumb(format!(r#"<a href="{multitrack_link}">{multitrack_title_escaped}</a>"#));
    }

    let track_title = &track.title;
    let page_title = format!("{t_downloads} – {track_title}");

    let render = |related_feeds| {
        layout.render(
            &body,
            build,
            related_feeds,
            root_prefix,
            site,
            &track.theme,
            &page_title
        )
    };

    if let Some(multitrack) = multitrack {
        let multitrack_permalink = &multitrack.permalink;
        let multitrack_prefix = format!("{root_prefix}{multitrack_permalink}/");
        let related_feeds = RelatedFeeds::available(
            &multitrack.feeds,
            Prefix::new(&multitrack_prefix)
        );

        render(related_feeds)
    } else {
        render(RelatedFeeds::NotAvailable)
    }
}
