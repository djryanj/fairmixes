// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::io;
use std::path::Path;
use std::sync::Mutex;

use chrono::NaiveDate;
use indoc::{formatdoc, indoc};
use url::Url;

use faircamp_util::html_escape_outside_attribute;

use crate::{
    Cache,
    Context,
    CoverGenerator,
    DescribedImage,
    DownloadAccess,
    DownloadFormat,
    ExtraDownloads,
    Feeds,
    Link,
    Price,
    Permalink,
    Presentation,
    Release,
    StreamingQuality,
    TagAgenda,
    ThemeFont,
    ThemeMode,
    ThemePaint,
    TrackNumbering,
    Waveforms
};

use super::MAX_SYNOPSIS_CHARS;
use super::{
    attribute_error_with_snippet,
    element_error_with_snippet,
    item_error_with_snippet,
    not_supported_error,
    platform_printer
};

const RELEASE_OPTIONS: &[&str] = &[
    "artist",
    "copy_link",
    "cover",
    "date",
    "download_code",
    "download_codes",
    "embedding",
    "feeds",
    "index_page",
    "link",
    "m3u",
    "more",
    "more_label",
    "offline",
    "payment_info",
    "permalink",
    "presentation",
    "release_artist",
    "release_artists",
    "release_download_access",
    "release_downloads",
    "release_extras",
    "release_price",
    "speed_controls",
    "streaming_quality",
    "synopsis",
    "tags",
    "theme",
    "title",
    "track_artist",
    "track_artists",
    "track_download_access",
    "track_downloads",
    "track_extras",
    "track_numbering",
    "track_price",
    "unlisted",
    "unlock_info"
];

pub fn read_release_manifest(
    cache: &Mutex<Cache>,
    context: &Context,
    dir: &Path,
    manifest_path: &Path,
    release: &mut Release
) -> Result<(), io::Error> {
    let content = fs::read_to_string(manifest_path)?;

    let document = match enolib::parse_with_printer(&content, platform_printer()) {
        Ok(document) => document,
        Err(err) => {
            let error = format!("Syntax error in {}:{} ({})", manifest_path.display(), err.line, err);
            release.manifest_errors.push(error);
            return Ok(());
        }
    };

    for element in document.elements() {
        match element.key() {
            "copy_link" => 'copy_link: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "enabled" => release.copy_link.set_local(true),
                                "disabled" => release.copy_link.set_local(false),
                                _ => {
                                    let message = "This copy_link setting was not recognized (supported values are 'enabled' and 'disabled')";
                                    let error = element_error_with_snippet(element, manifest_path, message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'copy_link;
                    }
                }

                let message = "copy_link needs to be provided as a field with a value, e.g.: 'copy_link: disabled'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "cover" => 'cover: {
                if let Ok(field) = element.as_field() {
                    if let Ok(attributes) = field.attributes() {
                        let mut path_relative_to_catalog = None;
                        let mut description = None;

                        for attribute in attributes {
                            match attribute.key() {
                                "description" => {
                                    if let Some(value) = attribute.value() {
                                        description = Some(value.to_string());
                                    }
                                }
                                "file" => {
                                    // file is a path relative to the manifest
                                    if let Some(value) = attribute.value() {
                                        let absolute_path = dir.join(value);
                                        if absolute_path.exists() {
                                            path_relative_to_catalog = Some(absolute_path.strip_prefix(&context.catalog_dir).unwrap().to_path_buf());
                                        } else {
                                            let message = format!("The referenced file was not found ({})", absolute_path.display());
                                            let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                            release.manifest_errors.push(error);
                                        }

                                    }
                                }
                                _ => {
                                    let message = "The key/name of this attribute was not recognized, only 'description' and 'file' are recognized inside a cover field";
                                    let error = element_error_with_snippet(element, manifest_path, message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        if let Some(path) = path_relative_to_catalog {
                            let image = cache.lock().unwrap().get_or_create_image(context, &path);
                            release.cover = Some(DescribedImage::new(description, image));
                        }

                        break 'cover;
                    }
                }

                let message = "cover needs to be provided as a field with attributes, e.g.:\n\ncover:\ndescription = Alice, looking amused\nfile = alice.jpg";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "date" => 'date: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match NaiveDate::parse_from_str(value, "%Y-%m-%d") {
                                Ok(date) => release.date = Some(date),
                                Err(err) => {
                                    let message = format!("Invalid date value '{value}': {err}");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        } else {
                            release.date = None;
                        }

                        break 'date;
                    }
                }

                let message = "date needs to be provided as a field with a value following the pattern YYYY-MM-DD, e.g.: 'date: 1999-31-12'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "download_code" => 'download_code: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match Permalink::new(value) {
                                Ok(_) => {
                                    release.download_codes.set_local(vec![value.to_string()]);
                                }
                                Err(err) => {
                                    let message = format!("The download code '{value}' contains non-permitted characters ({err})");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'download_code;
                    }
                }

                let message = "download_code needs to be provided as a field with a value, e.g.: 'download_code: enterfriend'\n\nFor multiple download_codes specify the download_codes field:\n\ndownload_codes:\n- enterfriend\n- enteralternative";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "download_codes" => 'download_codes: {
                if let Ok(field) = element.as_field() {
                    if let Ok(items) = field.items() {
                        let download_codes = items
                            .iter()
                            .filter_map(|item| {
                                match item.value() {
                                    Some(value) => {
                                        match Permalink::new(value) {
                                            Ok(_) => Some(value.to_string()),
                                            Err(err) => {
                                                let message = format!("The download code '{value}' contains non-permitted characters ({err})");
                                                let error = item_error_with_snippet(item, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                                None
                                            }
                                        }
                                    }
                                    None => None
                                }
                            })
                            .collect();

                        release.download_codes.set_local(download_codes);

                        break 'download_codes;
                    }
                }

                let message = "download_codes needs to be provided as a field with items, e.g.:\n\ndownload_codes:\n- enterfriend\n- enteralternative";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "embedding" => 'embedding: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "disabled" => release.embedding.set_local(false),
                                "enabled" => release.embedding.set_local(true),
                                _ => {
                                    let message = format!("The value '{value}' is not recognized for the embedding option, allowed values are 'enabled' and 'disabled'");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'embedding;
                    }
                }

                let message = "embedding needs to be provided as a field with the value 'enabled' or 'disabled', e.g.: 'embedding: enabled'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "feeds" => 'feeds: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "all" => {
                                    // TODO: Here and elsewhere: Technically this could be something
                                    // else than "PropagatingInOut" (PropagatingIn?) as it does not
                                    // apply at lower levels anymore - ties in with more diversely
                                    // typed Propagation (CatalogPropagation vs. ReleasePropagation)
                                    release.feeds.set_local(Feeds::ALL);
                                }
                                "atom" => {
                                    release.feeds.set_local(Feeds::ATOM_ONLY);
                                }
                                "disabled" => {
                                    release.feeds.set_local(Feeds::DISABLED);
                                }
                                "generic_rss" => {
                                    release.feeds.set_local(Feeds::GENERIC_RSS_ONLY);
                                }
                                "media_rss" => {
                                    release.feeds.set_local(Feeds::MEDIA_RSS_ONLY);
                                }
                                "podcast_rss" => {
                                    release.feeds.set_local(Feeds::PODCAST_RSS_ONLY);
                                }
                                _ => {
                                    let message = "This feeds option was not recognized (supported values are 'all', 'atom', 'generic_rss', 'media_rss', 'podcast_rss' and 'disabled')";
                                    let error = element_error_with_snippet(element, manifest_path, message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'feeds;
                    } else if let Ok(items) = field.items() {
                        let mut feeds = Feeds::DISABLED;

                        for item in items {
                            if let Some(value) = item.value() {
                                match value {
                                    "all" => {
                                        feeds.atom = true;
                                        feeds.media_rss = true;
                                        feeds.podcast_rss = true;
                                    }
                                    "atom" => {
                                        feeds.atom = true;
                                    }
                                    "disabled" => {
                                        feeds.atom = false;
                                        feeds.media_rss = false;
                                        feeds.podcast_rss = false;
                                    }
                                    "generic_rss" => {
                                        feeds.generic_rss = true;
                                    }
                                    "media_rss" => {
                                        feeds.media_rss = true;
                                    }
                                    "podcast_rss" => {
                                        feeds.podcast_rss = true;
                                    }
                                    _ => {
                                        let message = "This feeds option was not recognized (supported values are 'atom', 'generic_rss', 'media_rss', 'podcast_rss', as well as the additional 'all' and 'disabled' in the 'feeds: all' form of the option)";
                                        let error = item_error_with_snippet(item, manifest_path, message);
                                        release.manifest_errors.push(error);
                                    }
                                }
                            }
                        }

                        release.feeds.set_local(feeds);

                        break 'feeds;
                    }
                }

                let message = indoc!("
                    feeds needs to be provided either as a field with a value (e.g. 'feeds: all', with available options being 'all', 'atom', 'generic_rss', 'media_rss', 'podcast_rss' and 'disabled') or as a field with items, e.g.:

                    feeds:
                    - media_rss
                    - podcast_rss

                    (available options here being: 'atom', 'generic_rss', 'media_rss' and 'podcast_rss')
                ");
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "index_page" => {
                if element.is_flag() {
                    release.index_page = true;
                } else {
                    let message = "index_page needs to be provided as a flag, that is, exactly as 'index_page' (without colon and without value)";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    release.manifest_errors.push(error);
                }
            }
            "link" => 'link: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            if value.starts_with('#') {
                                let message = formatdoc!(r#"
                                    For internal, anchor-only links it is mandatory to provide a label, therefore please use the extended form as a field with attributes, e.g.:

                                    link:
                                    label = Some label
                                    url = {value}
                                "#);
                                let error = element_error_with_snippet(element, manifest_path, &message);
                                release.manifest_errors.push(error);
                            } else {
                                match Url::parse(value) {
                                    Ok(_) => {
                                        let link = Link::url(value);
                                        release.links.push(link);
                                    }
                                    Err(err) => {
                                        let message = formatdoc!(r##"
                                            The url supplied for the link seems to be malformed ({err}).
                                            Full urls (e.g. "https://example.com") and internal references (e.g. "#example") are supported.
                                        "##);
                                        let error = element_error_with_snippet(element, manifest_path, &message);
                                        release.manifest_errors.push(error);
                                    }
                                }
                            }
                        }

                        break 'link;
                    } else if let Ok(attributes) = field.attributes() {
                        let mut hidden = false;
                        let mut label = None;
                        let mut rel_me = false;
                        let mut url = None;

                        for attribute in attributes {
                            match attribute.key() {
                                "label" => {
                                    if let Some(value) = attribute.value() {
                                        label = Some(value.to_string());
                                    }
                                }
                                "url" => {
                                    if let Some(value) = attribute.value() {
                                        if value.starts_with('#') {
                                            url = Some(value.to_string());
                                        } else {
                                            match Url::parse(value) {
                                                Ok(_) => url = Some(value.to_string()),
                                                Err(err) => {
                                                    let message = formatdoc!(r##"
                                                        The url supplied for the link seems to be malformed ({err}).
                                                        Full urls (e.g. "https://example.com") and internal references (e.g. "#example") are supported.
                                                    "##);
                                                    let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                    release.manifest_errors.push(error);
                                                }
                                            }
                                        }
                                    }
                                }
                                "verification" => {
                                    if let Some(value) = attribute.value() {
                                        match value {
                                            "rel-me" => {
                                                hidden = false;
                                                rel_me = true;
                                            }
                                            "rel-me-hidden" => {
                                                hidden = true;
                                                rel_me = true;
                                            }
                                            _ => {
                                                let message = format!("The verification attribute value '{value}' is not recognized, allowed are 'rel-me' and 'rel-me-hidden'");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                other => {
                                    let message = format!("The attribute '{other}' is not recognized here (supported attributes are 'label', 'url' and 'verification'");
                                    let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        if let Some(url) = url {
                            if url.starts_with('#') {
                                if hidden || rel_me {
                                    let message = format!("For internal, anchor-only links the verification option is not supported, please remove it from your link to '{url}'.");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                } else if label.is_none() {
                                    let message = formatdoc!(r#"
                                        For internal, anchor-only links it is mandatory to provide a label, therefore please provide one for your link to '{url}' like this:

                                        link:
                                        label = Some label
                                        url = {url}
                                    "#);
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                } else {
                                    let link = Link::anchor(url, label.unwrap());
                                    release.links.push(link);
                                }
                            } else {
                                let link = Link::full(hidden, label, rel_me, url);
                                release.links.push(link);
                            }
                        } else {
                            let message = "The link option must supply an url attribute at least, e.g.:\n\nlink:\nurl = https://example.com";
                            let error = element_error_with_snippet(element, manifest_path, message);
                            release.manifest_errors.push(error);
                        }

                        break 'link;
                    }
                }

                let message = indoc!(r#"
                    link must be provided as a basic field with a value (e.g. 'link: https://example.com') or in its extended form as a field with attributes, e.g.:

                    link:
                    label = Example
                    url = https://example.com
                "#);
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "m3u" => 'm3u: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "disabled" => release.m3u.set_local(false),
                                "enabled" => release.m3u.set_local(true),
                                _ => {
                                    let message = format!("The value '{value}' is not recognized for the m3u option, allowed values are 'enabled' and 'disabled'");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'm3u;
                    }
                }

                let message = "m3u needs to be provided as a field with the value 'enabled' or 'disabled', e.g.: 'm3u: enabled'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "more" => {
                if let Ok(embed) = element.as_embed() {
                    if let Some(value) = embed.value() {
                        release.more = Some(value.to_string());
                    } else {
                        release.more = None;
                    }
                } else {
                    let message = "The 'more' option needs to be provided as an embed, e.g.:\n-- more\nA long-form 'more' text\n--more";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    release.manifest_errors.push(error);
                }
            }
            "more_label" => 'more_label: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            release.more_label.set_local(Some(value.to_string()));
                        }

                        break 'more_label;
                    }
                }

                let message = "more_label needs to be provided as a field with a value, e.g.: 'more_label: About'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "offline" => {
                if element.is_flag() {
                    release.offline = true;
                } else {
                    let message = "offline needs to be provided as a flag, that is, exactly as 'offline' (without colon and without value)";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    release.manifest_errors.push(error);
                }
            }
            "payment_info" => {
                if let Ok(embed) = element.as_embed() {
                    if let Some(value) = embed.value() {
                        release.payment_info.set_local(Some(value.to_string()));
                    }
                } else {
                    let message = "payment_info needs to be provided as an embed, e.g.:\n-- payment_info\nThe payment info text\n--payment_info";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    release.manifest_errors.push(error);
                }
            }
            "permalink" => 'permalink: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match Permalink::new(value) {
                                Ok(permalink) => release.permalink = Some(permalink),
                                Err(err) => {
                                    let message = format!("There is a problem with the permalink '{value}': {err}");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'permalink;
                    }
                }

                let message = "permalink needs to be provided as a field with a value, e.g.: 'permalink: such-perma-wow'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "presentation" => 'presentation: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "album" => release.presentation = Presentation::Album,
                                "podcast" => release.presentation = Presentation::Podcast,
                                _ => {
                                    let message = "This presentation setting was not recognized (supported values are 'album' and 'podcast')";
                                    let error = element_error_with_snippet(element, manifest_path, message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'presentation;
                    }
                }

                let message = "presentation needs to be provided as a field with a value, e.g.: 'presentation: podcast'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "release_artist" => 'release_artist: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            release.artists_from_manifest = vec![value.to_string()];
                        }

                        break 'release_artist;
                    }
                }

                let message = "release_artist needs to be provided as a field with a value, e.g.: 'release_artist: Alice'\n\nFor multiple artists specify the release_artists field:\n\nrelease_artists:\n- Alice\n- Bob";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "release_artists" => 'release_artists: {
                if let Ok(field) = element.as_field() {
                    if let Ok(items) = field.items() {
                        release.artists_from_manifest = items
                            .iter()
                            .filter_map(|item| item.optional_value().ok().flatten())
                            .collect();

                        break 'release_artists;
                    }
                }

                let message = "release_artists needs to be provided as a field with items, e.g.:\n\nrelease_artists:\n- Alice\n- Bob";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "release_download_access" => 'release_download_access: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "code" => release.release_download_access.set_local(DownloadAccess::Code),
                                "disabled" => release.release_download_access.set_local(DownloadAccess::Disabled),
                                "free" => release.release_download_access.set_local(DownloadAccess::Free),
                                "paycurtain" => release.release_download_access.set_local(DownloadAccess::Paycurtain),
                                other if other.starts_with("http://") || other.starts_with("https://") => {
                                    match Url::parse(value) {
                                        Ok(_) => {
                                            release.release_download_access.set_local(DownloadAccess::External { link: value.to_string() });
                                        }
                                        Err(err) => {
                                            let message = format!("This external downloads url is somehow not valid ({err})");
                                            let error = element_error_with_snippet(element, manifest_path, &message);
                                            release.manifest_errors.push(error);
                                        }
                                    }
                                }
                                _ => {
                                    let message = "This release_download_access setting was not recognized (supported values are 'code', 'disabled', 'free', 'paycurtain' or an external url like 'https://example.com')";
                                    let error = element_error_with_snippet(element, manifest_path, message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'release_download_access;
                    }
                }

                let message = "release_download_access needs to be provided as a field with the value 'code', 'disabled', 'free', 'paycurtain' or an external url like 'https://example.com', e.g.: 'release_download_access: code'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "release_downloads" => 'release_downloads: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match DownloadFormat::from_key(value) {
                                Some(format) => {
                                    release.release_download_formats.set_local(vec![format]);
                                }
                                None => {
                                    let message = format!("The download format '{value}' is not supported (All available formats: 'aac', 'aiff', 'alac', 'flac', 'mp3', 'ogg_vorbis', 'opus', 'opus_48', 'opus_96', 'opus_128' and 'wav')");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'release_downloads;
                    } else if let Ok(items) = field.items() {
                        let download_formats = items
                            .iter()
                            .filter_map(|item| {
                                match item.value() {
                                    Some(value) => {
                                        match DownloadFormat::from_key(value) {
                                            Some(format) => Some(format),
                                            None => {
                                                let message = format!("The download format '{value}' is not supported (All available formats: 'aac', 'aiff', 'alac', 'flac', 'mp3', 'ogg_vorbis', 'opus', 'opus_48', 'opus_96', 'opus_128' and 'wav')");
                                                let error = item_error_with_snippet(item, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                                None
                                            }
                                        }
                                    }
                                    None => None
                                }
                            })
                            .collect();

                        release.release_download_formats.set_local(download_formats);

                        break 'release_downloads;
                    }
                }

                let message = "release_downloads needs to be provided either as a field with a value (e.g. 'release_downloads: mp3') or as a field with items, e.g.:\n\nrelease_downloads:\n- mp3\n- flac\n- opus\n\n(All available formats: 'aac', 'aiff', 'alac', 'flac', 'mp3', 'ogg_vorbis', 'opus', 'opus_48', 'opus_96', 'opus_128' and 'wav')";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "release_extras" => 'release_extras: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "bundled" => release.release_extra_downloads.set_local(ExtraDownloads::BUNDLED),
                                "disabled" => release.release_extra_downloads.set_local(ExtraDownloads::DISABLED),
                                "separate" => release.release_extra_downloads.set_local(ExtraDownloads::SEPARATE),
                                _ => {
                                    let message = format!("The value '{value}' is not supported (allowed are: 'bundled', 'disabled' or 'separate'");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'release_extras;
                    } else if let Ok(items) = field.items() {
                        let mut extra_downloads = ExtraDownloads::DISABLED;

                        for item in items {
                            match item.value() {
                                Some("bundled") => extra_downloads.bundled = true,
                                Some("disabled") => extra_downloads = ExtraDownloads::DISABLED,
                                Some("separate") => extra_downloads.separate = true,
                                Some(other) => {
                                    let message = format!("The value '{other}' is not supported (allowed are: 'bundled', 'disabled' or 'separate'");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                                None => ()
                            }
                        }

                        release.release_extra_downloads.set_local(extra_downloads);

                        break 'release_extras;
                    }
                }

                let message = "release_extras needs to be provided either as a field with a value (e.g. 'release_extras: disabled') or as a field with items, e.g.:\n\nrelease_extras:\n- bundled\n- separate\n\n(The available options are 'bundled', 'disabled' and 'separate')";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "release_price" => 'release_price: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match Price::new_from_price_string(value) {
                                Ok(price) => {
                                    release.release_price.set_local(price);
                                }
                                Err(err) => {
                                    let message = format!("Invalid price value ({err})");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'release_price;
                    }
                }

                let message = "release_price needs to be provided as a field with a currency and price (range) value, e.g.: 'release_price: USD 0+', 'release_price: 3.50 GBP', 'release_price: INR 230+' or 'release_price: JPY 400-800'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "speed_controls" => 'speed_controls: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "disabled" => release.speed_controls.set_local(false),
                                "enabled" => release.speed_controls.set_local(true),
                                _ => {
                                    let message = format!("The value '{value}' is not supported (allowed are: 'enabled' or 'disabled'");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'speed_controls;
                    }
                }

                let message = "speed_controls needs to be provided as a field with the value 'enabled' or 'disabled' (e.g. 'speed_controls: enabled')";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "streaming_quality" => 'streaming_quality: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match StreamingQuality::from_key(value) {
                                Ok(streaming_quality) => release.streaming_quality.set_local(streaming_quality),
                                Err(err) => {
                                    let error = element_error_with_snippet(element, manifest_path, &err);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'streaming_quality;
                    }
                }

                let message = "streaming_quality needs to be provided as a field with a value, e.g.: 'streaming_quality: frugal'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "synopsis" => {
                if let Ok(embed) = element.as_embed() {
                    if let Some(value) = embed.value() {
                        let synopsis_chars = value.chars().count();

                        if synopsis_chars <= MAX_SYNOPSIS_CHARS {
                            let synopsis_escaped = html_escape_outside_attribute(value);
                            release.synopsis = Some(synopsis_escaped);
                        } else {
                            let message = format!("Synopsis is too long ({synopsis_chars}/{MAX_SYNOPSIS_CHARS} characters)");
                            let error = element_error_with_snippet(element, manifest_path, &message);
                            release.manifest_errors.push(error);
                        }
                    } else {
                        release.synopsis = None;
                    }
                } else {
                    let message = "synopsis needs to be provided as an embed, e.g.:\n-- synopsis\nThis is a synopsis\n--synopsis";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    release.manifest_errors.push(error);
                }
            }
            "tags" => 'tags: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "copy" => {
                                    release.tag_agenda.set_local(TagAgenda::Copy);
                                }
                                "normalize" => {
                                    release.tag_agenda.set_local(TagAgenda::normalize());
                                }
                                "remove" => {
                                    release.tag_agenda.set_local(TagAgenda::Remove);
                                }
                                _ => {
                                    let message = format!("The value '{value}' is not recognized for the tags option, allowed values are 'copy', 'normalize' and 'remove'");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'tags;
                    } else if let Ok(attributes) = field.attributes() {
                        let mut tag_agenda = TagAgenda::Remove;

                        for attribute in attributes {
                            if let Some(value) = attribute.value() {
                                if let Err(err) = tag_agenda.set(attribute.key(), value) {
                                    let error = attribute_error_with_snippet(attribute, manifest_path, &err);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        release.tag_agenda.set_local(tag_agenda);

                        break 'tags;
                    }
                }

                let message = "tags needs to be provided either as a field with a value (allowed are 'copy', 'normalize' and 'remove') - e.g.: 'tags: copy' - or as a field with attributes, e.g.:\n\ntags:\ntitle = copy\nartist = rewrite\nalbum_artist = remove";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "theme.dark" => 'dark: {
                let mut paint = ThemePaint::new();

                if let Ok(field) = element.as_field() {
                    if let Ok(attributes) = field.attributes() {
                        for attribute in attributes {
                            match attribute.key() {
                                "accent_brightening" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                            Some(percentage) => paint.accent_brightening = Some(percentage),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'accent_brightening' (accepts a percentage in the range 0-100 - without the % sign)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                "accent_chroma" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                            Some(percentage) => paint.accent_chroma = Some(percentage),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'accent_chroma' (accepts a percentage in the range 0-100 - without the % sign)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                "accent_hue" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u16>().ok().filter(|degrees| *degrees <= 360) {
                                            Some(degrees) => paint.accent_hue = Some(degrees),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'accent_hue' (accepts an amount of degrees in the range 0-360)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                "background_alpha" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                            Some(percentage) => paint.background_alpha = Some(percentage),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'background_alpha' (accepts a percentage in the range 0-100 - without the % sign)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                "background_image" => {
                                    if let Some(Ok(path_relative_to_manifest)) = attribute.optional_value::<String>() {
                                        let absolute_path = manifest_path.parent().unwrap().join(&path_relative_to_manifest);
                                        if absolute_path.exists() {
                                            let path_relative_to_catalog = absolute_path.strip_prefix(&context.catalog_dir).unwrap();
                                            let image = cache.lock().unwrap().get_or_create_image(context, path_relative_to_catalog);
                                            paint.background_image = Some(image);
                                        } else {
                                            let message = format!("Invalid background_image setting value '{path_relative_to_manifest}' (The referenced file was not found)");
                                            let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                            release.manifest_errors.push(error);
                                        }
                                    }
                                }
                                "base_chroma" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                            Some(percentage) => paint.base_chroma = Some(percentage),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'base_chroma' (accepts a percentage in the range 0-100 - without the % sign)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                "base_hue" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u16>().ok().filter(|degrees| *degrees <= 360) {
                                            Some(degrees) => paint.base_hue = Some(degrees),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'base_hue' (accepts an amount of degrees in the range 0-360)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                "dynamic_range" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                            Some(percentage) => paint.dynamic_range = Some(percentage),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'dynamic_range' (accepts a percentage in the range 0-100 - without the % sign)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                other => {
                                    let message = format!("The attribute '{other}' is not recognized here (supported attributes are 'accent_brightening', 'accent_chroma', 'accent_hue', 'background_alpha', 'background_image', 'base_chroma', 'base_hue' and 'dynamic_range')");
                                    let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'dark;
                    }
                }

                release.theme.dark.set_local(paint);

                let message = indoc!("
                    theme.dark needs to be provided as a field with attributes, e.g.:

                    theme.dark:
                    base_chroma = 20
                    base_hue = 90
                    dynamic_range = 40
                ");
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "theme.light" => 'light: {
                let mut paint = ThemePaint::new();

                if let Ok(field) = element.as_field() {
                    if let Ok(attributes) = field.attributes() {
                        for attribute in attributes {
                            match attribute.key() {
                                "accent_brightening" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                            Some(percentage) => paint.accent_brightening = Some(percentage),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'accent_brightening' (accepts a percentage in the range 0-100 - without the % sign)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                "accent_chroma" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                            Some(percentage) => paint.accent_chroma = Some(percentage),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'accent_chroma' (accepts a percentage in the range 0-100 - without the % sign)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                "accent_hue" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u16>().ok().filter(|degrees| *degrees <= 360) {
                                            Some(degrees) => paint.accent_hue = Some(degrees),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'accent_hue' (accepts an amount of degrees in the range 0-360)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                "background_alpha" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                            Some(percentage) => paint.background_alpha = Some(percentage),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'background_alpha' (accepts a percentage in the range 0-100 - without the % sign)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                "background_image" => {
                                    if let Some(Ok(path_relative_to_manifest)) = attribute.optional_value::<String>() {
                                        let absolute_path = manifest_path.parent().unwrap().join(&path_relative_to_manifest);
                                        if absolute_path.exists() {
                                            let path_relative_to_catalog = absolute_path.strip_prefix(&context.catalog_dir).unwrap();
                                            let image = cache.lock().unwrap().get_or_create_image(context, path_relative_to_catalog);
                                            paint.background_image = Some(image);
                                        } else {
                                            let message = format!("Invalid background_image setting value '{path_relative_to_manifest}' (The referenced file was not found)");
                                            let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                            release.manifest_errors.push(error);
                                        }
                                    }
                                }
                                "base_chroma" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                            Some(percentage) => paint.base_chroma = Some(percentage),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'base_chroma' (accepts a percentage in the range 0-100 - without the % sign)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                "base_hue" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u16>().ok().filter(|degrees| *degrees <= 360) {
                                            Some(degrees) => paint.base_hue = Some(degrees),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'base_hue' (accepts an amount of degrees in the range 0-360)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                "dynamic_range" => {
                                    if let Some(value) = attribute.value() {
                                        match value.parse::<u8>().ok().filter(|percentage| *percentage <= 100) {
                                            Some(percentage) => paint.dynamic_range = Some(percentage),
                                            None => {
                                                let message = format!("Unsupported value '{value}' for 'dynamic_range' (accepts a percentage in the range 0-100 - without the % sign)");
                                                let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                other => {
                                    let message = format!("The attribute '{other}' is not recognized here (supported attributes are 'accent_brightening', 'accent_chroma', 'accent_hue', 'background_alpha', 'background_image', 'base_chroma', 'base_hue' and 'dynamic_range')");
                                    let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'light;
                    }
                }

                release.theme.light.set_local(paint);

                let message = indoc!("
                    theme.light needs to be provided as a field with attributes, e.g.:

                    theme.light:
                    base_chroma = 20
                    base_hue = 90
                    dynamic_range = 40
                ");
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "theme.mode" => 'mode: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match ThemeMode::from_key(value) {
                                Some(mode) => {
                                    release.theme.mode.set_local(mode);
                                }
                                None => {
                                    let message = format!("Invalid theme.mode setting value '{value}' (supported values are 'adaptive', 'dark' and 'light')");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'mode;
                    }
                }

                let message = indoc!("
                    theme.mode needs to be provided as a field, e.g.:

                    theme.mode: adaptive
                ");
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "theme.cover_generator" => 'cover_generator: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match CoverGenerator::from_key(value) {
                                Some(cover_generator) => {
                                    release.theme.cover_generator.set_local(cover_generator);
                                }
                                None => {
                                    let supported = CoverGenerator::ALL_GENERATORS
                                        .map(|key| format!("'{key}'"))
                                        .join(", ");

                                    let message = format!("Invalid theme.cover_generator setting value '{value}' (supported values are {supported})");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'cover_generator;
                    }
                }

                let example_generator = CoverGenerator::ALL_GENERATORS[0];
                let message = formatdoc!("
                    theme.cover_generator needs to be provided as a field, e.g.:

                    theme.cover_generator: {example_generator}
                ");
                let error = element_error_with_snippet(element, manifest_path, &message);
                release.manifest_errors.push(error);
            }
            "theme.round_corners" => 'round_corners: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "disabled" => {
                                    release.theme.round_corners.set_local(false);
                                }
                                "enabled" => {
                                    release.theme.round_corners.set_local(true);
                                }
                                _ => {
                                    let message = format!("Invalid round_corners setting value '{value}' (supported values are 'disabled' and 'enabled')");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'round_corners;
                    }
                }

                let message = formatdoc!("
                    theme.round_corners needs to be provided as a field, e.g.:

                    theme.round_corners: enabled
                ");
                let error = element_error_with_snippet(element, manifest_path, &message);
                release.manifest_errors.push(error);
            }
            "theme.system_font" => 'system_font: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "sans" => {
                                    release.theme.font.set_local(ThemeFont::SystemSans);
                                }
                                "mono" => {
                                    release.theme.font.set_local(ThemeFont::SystemMono);
                                }
                                _ => {
                                    let message = format!("Invalid system_font setting value '{value}' (supported values are 'sans' and 'mono')");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'system_font;
                    }
                }

                let message = formatdoc!("
                    theme.system_font needs to be provided as a field, e.g.:

                    theme.system_font: enabled
                ");
                let error = element_error_with_snippet(element, manifest_path, &message);
                release.manifest_errors.push(error);
            }
            "theme.waveforms" => 'waveforms: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match Waveforms::from_key(value) {
                                Some(waveforms) => {
                                    release.theme.waveforms.set_local(waveforms);
                                }
                                None => {
                                    let message = format!("Invalid waveforms setting value '{value}' (supported values are 'absolute', 'relative' and 'disabled')");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'waveforms;
                    }
                }

                let message = formatdoc!("
                    theme.waveforms needs to be provided as a field, e.g.:

                    theme.waveforms: absolute
                ");
                let error = element_error_with_snippet(element, manifest_path, &message);
                release.manifest_errors.push(error);
            }
            "title" => 'title: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            release.title_from_manifest = Some(value.to_string());
                        }

                        break 'title;
                    }
                }

                let message = "title needs to be provided as a field with a value, e.g.: 'title: Demotape'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "track_download_access" => 'track_download_access: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "code" => {
                                    release.track_download_access.set_local(DownloadAccess::Code);
                                }
                                "disabled" => {
                                    release.track_download_access.set_local(DownloadAccess::Disabled);
                                }
                                "free" => {
                                    release.track_download_access.set_local(DownloadAccess::Free);
                                }
                                "paycurtain" => {
                                    release.track_download_access.set_local(DownloadAccess::Paycurtain);
                                }
                                other if other.starts_with("http://") || other.starts_with("https://") => {
                                    match Url::parse(value) {
                                        Ok(_) => {
                                            release.track_download_access.set_local(DownloadAccess::External { link: value.to_string() });
                                        }
                                        Err(err) => {
                                            let message = format!("This external downloads url is somehow not valid ({err})");
                                            let error = element_error_with_snippet(element, manifest_path, &message);
                                            release.manifest_errors.push(error);
                                        }
                                    }
                                }
                                _ => {
                                    let message = "This track_download_access setting was not recognized (supported values are 'code', 'disabled', 'free', 'paycurtain' or an external url like 'https://example.com')";
                                    let error = element_error_with_snippet(element, manifest_path, message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'track_download_access;
                    }
                }

                let message = "track_download_access needs to be provided as a field with the value 'code', 'disabled', 'free', 'paycurtain' or an external url like 'https://example.com', e.g.: 'track_download_access: code'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "track_downloads" => 'track_downloads: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match DownloadFormat::from_key(value) {
                                Some(format) => {
                                    release.track_download_formats.set_local(vec![format]);
                                }
                                None => {
                                    let message = format!("The download format '{value}' is not supported (All available formats: 'aac', 'aiff', 'alac', 'flac', 'mp3', 'ogg_vorbis', 'opus', 'opus_48', 'opus_96', 'opus_128' and 'wav')");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'track_downloads;
                    } else if let Ok(items) = field.items() {
                        let download_formats = items
                            .iter()
                            .filter_map(|item| {
                                match item.value() {
                                    Some(value) => {
                                        match DownloadFormat::from_key(value) {
                                            Some(format) => Some(format),
                                            None => {
                                                let message = format!("The download format '{value}' is not supported (All available formats: 'aac', 'aiff', 'alac', 'flac', 'mp3', 'ogg_vorbis', 'opus', 'opus_48', 'opus_96', 'opus_128' and 'wav')");
                                                let error = item_error_with_snippet(item, manifest_path, &message);
                                                release.manifest_errors.push(error);
                                                None
                                            }
                                        }
                                    }
                                    None => None
                                }
                            })
                            .collect();

                        release.track_download_formats.set_local(download_formats);

                        break 'track_downloads;
                    }
                }

                let message = "track_downloads needs to be provided either as a field with a value (e.g. 'track_downloads: mp3') or as a field with items, e.g.:\n\ntrack_downloads:\n- mp3\n- flac\n- opus\n\n(All available formats: 'aac', 'aiff', 'alac', 'flac', 'mp3', 'ogg_vorbis', 'opus', 'opus_48', 'opus_96', 'opus_128' and 'wav')";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "track_extras" => 'track_extras: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "disabled" => release.track_extra_downloads.set_local(false),
                                "enabled" => release.track_extra_downloads.set_local(true),
                                _ => {
                                    let message = format!("The value '{value}' is not supported (allowed are: 'disabled' or 'enabled'");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'track_extras;
                    }
                }

                let message = "track_extras needs to be provided as a field with the value 'disabled' or 'enabled' (e.g. 'track_extras: disabled')";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "track_numbering" => 'track_numbering: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match TrackNumbering::from_key(value) {
                                Some(variant) => release.track_numbering.set_local(variant),
                                None => {
                                    let message = format!("track_numbering value '{value}' was not recognized (supported values are 'arabic', 'arabic-dotted', 'arabic-padded', 'disabled', 'hexadecimal', 'hexadecimal-padded', 'roman' and 'roman-dotted')");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'track_numbering;
                    }
                }

                let message = "track_numbering needs to be provided as a field with a value, e.g.: 'track_numbering: arabic-dotted'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "track_price" => 'track_price: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match Price::new_from_price_string(value) {
                                Ok(price) => release.track_price.set_local(price),
                                Err(err) => {
                                    let message = format!("Invalid price value ({err})");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    release.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'track_price;
                    }
                }

                let message = "track_price needs to be provided as a field with a currency and price (range) value, e.g.: 'track_price: USD 0+', 'track_price: 3.50 GBP', 'track_price: INR 230+' or 'track_price: JPY 400-800'";
                let error = element_error_with_snippet(element, manifest_path, message);
                release.manifest_errors.push(error);
            }
            "unlisted" => {
                if element.is_flag() {
                    release.unlisted = true;
                } else {
                    let message = "unlisted needs to be provided as a flag, that is, exactly as 'unlisted' (without colon and without value)";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    release.manifest_errors.push(error);
                }
            }
            "unlock_info" => {
                if let Ok(embed) = element.as_embed() {
                    if let Some(value) = embed.value() {
                        release.unlock_info.set_local(Some(value.to_string()));
                    }
                } else {
                    let message = "unlock_info needs to be provided as an embed, e.g.:\n-- unlock_info\nThe text instructing on how to get a download code\n--unlock_info";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    release.manifest_errors.push(error);
                }
            }
            other => {
                let message = not_supported_error("release.eno", other, RELEASE_OPTIONS);

                let error = element_error_with_snippet(element, manifest_path, &message);
                release.manifest_errors.push(error);
            }
        }
    }

    Ok(())
}
