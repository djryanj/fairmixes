// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;

use indoc::formatdoc;

use faircamp_core::{
    ProcArchive,
    ProcAudioFormat,
    ProcMultitrack,
    ProcSite,
    SortDirection
};
use faircamp_util::{hash_with_salt, html_escape_outside_attribute};

use crate::{
    Build,
    Layout,
    RelatedFeeds,
    MultitrackPrefix,
    RootPrefix
};
use crate::download_format_description;
use crate::paths::{
    cover_image_target_filename,
    index_suffix
};
use crate::widgets::{
    compact_release_identifier,
    download_entry
};

/// The download page itself, providing direct links to the (zip) archive
/// files and/or individual tracks download links.
pub fn multitrack_download_html(
    build: &Build,
    multitrack: &ProcMultitrack,
    site: &ProcSite
) -> String {
    let index_suffix = index_suffix(site);

    // The nesting depth is constant, although the path might be different, e.g.:
    // - example.com/multitrack/download/code/ (for download code protected downloads)
    // - example.com/multitrack/download/hash/ (for downloads that are free or behind a paycurtain)
    let root_prefix = RootPrefix::new("../../../");
    let translations = &build.locale.translations;

    let mut layout = Layout::new();

    layout.no_indexing();

    let mut multitrack_archives_sorted: Vec<&ProcArchive> = multitrack.archives.iter().collect();

    multitrack_archives_sorted.sort_by(|a, b|
        ProcArchive::cmp_download_rank(a, b, SortDirection::Asc)
    );

    let mut multitrack_archive_formats_flattened: Vec<&ProcAudioFormat> = Vec::new();

    for archive in &multitrack_archives_sorted {
        for format in &archive.formats {
            if !multitrack_archive_formats_flattened
                .iter()
                .any(|iterated_format| *iterated_format == format)
            {
                multitrack_archive_formats_flattened.push(&format);
            }
        }
    }

    let t_recommended_format =  &translations.recommended_format;
    let download_hints = ProcAudioFormat::with_recommendation(&multitrack_archive_formats_flattened)
        .into_iter()
        .map(|(format, recommended)| {
            let description = download_format_description(format, translations);
            let user_label = format.user_label();
            let recommendation = if recommended { format!(" ({t_recommended_format})") } else { String::new() };
            formatdoc!("
                <div>
                    {user_label}: <span>{description}{recommendation}</span>
                </div>
            ")
        })
        .collect::<Vec<String>>()
        .join("\n");

    let multitrack_prefix = MultitrackPrefix::new("../../");

    let multitrack_link = if multitrack.homepage {
        format!("../../..{index_suffix}")
    } else {
        format!("../..{index_suffix}")
    };

    let compact_release_identifier_rendered = compact_release_identifier(
        build,
        index_suffix,
        multitrack,
        &multitrack_link,
        multitrack_prefix,
        root_prefix,
        site
    );

    let multitrack_downloads = if !multitrack_archives_sorted.is_empty() {
        let multitrack_downloads = multitrack_archives_sorted
            .iter()
            .map(|archive| {
                let asset_basename = &multitrack.asset_basename;
                let archive_filename = format!("{asset_basename}.zip");

                let archive_hash = hash_with_salt(&site.url_salt, |hasher| {
                    multitrack.permalink.hash(hasher);
                    archive.key.hash(hasher);
                    archive_filename.hash(hasher);
                });

                let archive_filename_urlencoded = urlencoding::encode(&archive_filename);

                let format_dir = &archive.key;

                let formats_label = archive.formats
                    .iter()
                    .map(|format| format.user_label())
                    .collect::<Vec<String>>()
                    .join(", ");

                download_entry(
                    format!("{multitrack_prefix}{format_dir}/{archive_hash}/{archive_filename_urlencoded}"),
                    &formats_label,
                    archive.size
                )
            })
            .collect::<Vec<String>>()
            .join("");

        formatdoc!(r#"
            <div class="download_formats" style="margin-bottom: 1rem;">
                {multitrack_downloads}
            </div>
        "#)
    } else {
        String::new()
    };

    let extra_downloads = if
        multitrack.extra_downloads.separate() &&
        (multitrack.cover.is_some() || !multitrack.extras.is_empty())
    {
        let cover_entry = if let Some(cover) = &multitrack.cover {
            let largest_cover_asset = cover.largest();
            let filename = cover_image_target_filename(largest_cover_asset, &cover.content_hash);

            download_entry(
                format!("{multitrack_prefix}{filename}"),
                &translations.cover_image,
                largest_cover_asset.size
            )
        } else {
            String::new()
        };

        let extra_entries = if !multitrack.extras.is_empty() {
            multitrack.extras
                .iter()
                .map(|extra| {
                    let extra_hash = hash_with_salt(&site.url_salt, |hasher| {
                        multitrack.permalink.hash(hasher);
                        "extras".hash(hasher);
                        extra.sanitized_filename.hash(hasher);
                    });

                    let extra_filename_urlencoded = urlencoding::encode(&extra.sanitized_filename);

                    download_entry(
                        format!("{multitrack_prefix}extras/{extra_hash}/{extra_filename_urlencoded}"),
                        &extra.sanitized_filename,
                        extra.size
                    )
                })
                .collect::<Vec<String>>()
                .join("")
        } else {
            String::new()
        };

        let extras_label = multitrack.extras_label
            .as_deref()
            .unwrap_or(*translations.extras);

        let e_extras_label = html_escape_outside_attribute(extras_label);

        // TODO: The cover_entry should probably be moved outside of the "extras"
        // section (and be its own thing), because extras_label could now refer
        // solely to stuff that does not include the cover (e.g. "Lyrics")
        formatdoc!(r#"
            <div class="download_group">{e_extras_label}</div>

            <div class="download_formats" style="margin-bottom: 1rem;">
                {cover_entry}
                {extra_entries}
            </div>
        "#)
    } else {
        String::new()
    };

    let t_downloads = &translations.downloads;
    let body = formatdoc!(
        r##"
            <div class="page">
                <div class="page_center">
                    <div style="max-width: 28rem;">
                        <h1>{t_downloads}</h1>

                        {compact_release_identifier_rendered}
                        {multitrack_downloads}
                        {extra_downloads}

                        <div class="download_hints" id="hints">
                            {download_hints}
                        </div>
                    </div>
                </div>
            </div>
        "##
    );

    let multitrack_title = &multitrack.title;
    let multitrack_title_escaped = html_escape_outside_attribute(multitrack_title);

    layout.add_breadcrumb(format!(r#"<a href="{multitrack_link}">{multitrack_title_escaped}</a>"#));

    let page_title = format!("{t_downloads} – {multitrack_title}");

    let related_feeds = RelatedFeeds::available(
        &multitrack.feeds,
        multitrack_prefix.into_prefix()
    );

    layout.render(
        &body,
        build,
        related_feeds,
        root_prefix,
        site,
        &multitrack.theme,
        &page_title
    )
}
