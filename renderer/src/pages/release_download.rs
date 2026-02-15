// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;

use indoc::formatdoc;

use faircamp_core::{
    ProcArchive,
    ProcAudioFormat,
    ProcCatalog,
    ProcRelease,
    SortDirection
};
use faircamp_util::{hash_with_salt, html_escape_outside_attribute};

use crate::{
    Build,
    Layout,
    RelatedFeeds,
    ReleasePrefix,
    RootPrefix
};
use crate::download_format_description;
use crate::paths::{
    cover_image_target_filename,
    index_suffix
};
use crate::widgets::{compact_release_identifier, download_entry};

/// The download page itself, providing direct links to the (zip) archive
/// files and/or individual tracks download links.
pub fn release_download_html(
    build: &Build,
    catalog: &ProcCatalog,
    release: &ProcRelease
) -> String {
    let index_suffix = index_suffix(catalog);

    // The nesting depth is constant, although the path might be different, e.g.:
    // - example.com/release/download/code/ (for download code protected downloads)
    // - example.com/release/download/hash/ (for downloads that are free or behind a paycurtain)
    let root_prefix = RootPrefix("../../../");
    let translations = &build.locale.translations;

    let mut layout = Layout::new();

    layout.no_indexing();

    let mut release_archives_sorted: Vec<&ProcArchive> = release.archives.iter().collect();

    release_archives_sorted.sort_by(|a, b|
        ProcArchive::cmp_download_rank(a, b, SortDirection::Asc)
    );

    let mut release_archive_formats_flattened: Vec<&ProcAudioFormat> = Vec::new();

    for archive in &release_archives_sorted {
        for format in &archive.formats {
            if !release_archive_formats_flattened
                .iter()
                .any(|iterated_format| *iterated_format == format)
            {
                release_archive_formats_flattened.push(&format);
            }
        }
    }

    let t_recommended_format =  &translations.recommended_format;
    let download_hints = ProcAudioFormat::with_recommendation(&release_archive_formats_flattened)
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

    let release_prefix = ReleasePrefix("../../");
    let release_link = format!("../..{index_suffix}");

    let compact_release_identifier_rendered = compact_release_identifier(
        build,
        catalog,
        index_suffix,
        release,
        &release_link,
        release_prefix,
        root_prefix,
    );

    let release_downloads = if !release_archives_sorted.is_empty() {
        let release_downloads = release_archives_sorted
            .iter()
            .map(|archive| {
                let asset_basename = &release.asset_basename;
                let archive_filename = format!("{asset_basename}.zip");

                let archive_hash = hash_with_salt(&catalog.url_salt, |hasher| {
                    release.permalink.hash(hasher);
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
                    format!("{release_prefix}{format_dir}/{archive_hash}/{archive_filename_urlencoded}"),
                    &formats_label,
                    archive.size
                )
            })
            .collect::<Vec<String>>()
            .join("");

        formatdoc!(r#"
            <div class="download_formats" style="margin-bottom: 1rem;">
                {release_downloads}
            </div>
        "#)
    } else {
        String::new()
    };

    let extra_downloads = if release.extra_downloads.separate && (release.cover.is_some() || !release.extras.is_empty()) {
        let cover_entry = if let Some(cover) = &release.cover {
            let largest_cover_asset = cover.largest();
            let filename = cover_image_target_filename(largest_cover_asset, &cover.content_hash);

            download_entry(
                format!("{release_prefix}{filename}"),
                &translations.cover_image,
                largest_cover_asset.size
            )
        } else {
            String::new()
        };

        let extra_entries = if !release.extras.is_empty() {
            release.extras
                .iter()
                .map(|extra| {
                    let extra_hash = hash_with_salt(&catalog.url_salt, |hasher| {
                        release.permalink.hash(hasher);
                        "extras".hash(hasher);
                        extra.sanitized_filename.hash(hasher);
                    });

                    let extra_filename_urlencoded = urlencoding::encode(&extra.sanitized_filename);

                    download_entry(
                        format!("{release_prefix}extras/{extra_hash}/{extra_filename_urlencoded}"),
                        &extra.sanitized_filename,
                        extra.size
                    )
                })
                .collect::<Vec<String>>()
                .join("")
        } else {
            String::new()
        };

        let t_extras = &translations.extras;
        formatdoc!(r#"
            <div class="download_group">{t_extras}</div>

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
                        {release_downloads}
                        {extra_downloads}

                        <div class="download_hints" id="hints">
                            {download_hints}
                        </div>
                    </div>
                </div>
            </div>
        "##
    );

    let release_title = &release.title;
    let release_title_escaped = html_escape_outside_attribute(release_title);

    layout.add_breadcrumb(format!(r#"<a href="{release_link}">{release_title_escaped}</a>"#));

    let page_title = format!("{t_downloads} – {release_title}");

    let related_feeds = RelatedFeeds::available(
        &release.feeds,
        release_prefix.into_prefix()
    );

    layout.render(
        &body,
        build,
        catalog,
        related_feeds,
        root_prefix,
        &release.theme,
        &page_title
    )
}
