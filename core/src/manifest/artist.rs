// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::io;
use std::path::Path;
use std::sync::Mutex;

use indoc::{formatdoc, indoc};
use url::Url;

use faircamp_util::html_escape_outside_attribute;

use crate::{
    Artist,
    Cache,
    Context,
    CoverGenerator,
    DescribedImage,
    Feeds,
    Link,
    Permalink,
    ThemeFont,
    ThemeMode,
    ThemePaint,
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

const ARTIST_OPTIONS: &[&str] = &[
    "alias",
    "aliases",
    "copy_link",
    "external_page",
    "false_aliases",
    "feeds",
    "image",
    "index_page",
    "link",
    "m3u",
    "more",
    "more_label",
    "name",
    "offline",
    "permalink",
    "synopsis",
    "theme",
    "unlisted"
];

pub fn read_artist_manifest(
    artist: &mut Artist,
    cache: &Mutex<Cache>,
    context: &Context,
    dir: &Path,
    manifest_path: &Path
) -> Result<(), io::Error> {
    let content = fs::read_to_string(manifest_path)?;

    let document = match enolib::parse_with_printer(&content, platform_printer()) {
        Ok(document) => document,
        Err(err) => {
            let error = format!("Syntax error in {}:{} ({})", manifest_path.display(), err.line, err);
            artist.manifest_errors.push(error);
            return Ok(());
        }
    };

    for element in document.elements() {
        match element.key() {
            "alias" => 'alias: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            artist.aliases = vec![value.to_string()];
                        }

                        break 'alias;
                    }
                }

                let message = "alias needs to be provided as a field with a value, e.g.: 'alias: Älice'";
                let error = element_error_with_snippet(element, manifest_path, message);
                artist.manifest_errors.push(error);
            }
            "aliases" => 'aliases: {
                if let Ok(field) = element.as_field() {
                    if let Ok(items) = field.items() {
                        artist.aliases = items
                            .iter()
                            .filter_map(|item| item.value().map(|value| value.to_string()))
                            .collect();
                        break 'aliases;
                    }
                }

                let message = indoc!("
                    aliases needs to be provided as a field containing items, e.g.:

                    aliases:
                    - Älice
                    - Älicë
                ");
                let error = element_error_with_snippet(element, manifest_path, message);
                artist.manifest_errors.push(error);
            }
            "copy_link" => 'copy_link: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "enabled" => artist.copy_link.set_local(true),
                                "disabled" => artist.copy_link.set_local(false),
                                _ => {
                                    let message = "This copy_link setting was not recognized (supported values are 'enabled' and 'disabled')";
                                    let error = element_error_with_snippet(element, manifest_path, message);
                                    artist.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'copy_link;
                    }
                }

                let message = "copy_link needs to be provided as a field with a value, e.g.: 'copy_link: disabled'";
                let error = element_error_with_snippet(element, manifest_path, message);
                artist.manifest_errors.push(error);
            }
            "external_page" => 'external_page: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match Url::parse(value) {
                                Ok(_) => artist.external_page = Some(value.to_string()),
                                Err(err) => {
                                    let message = format!("The url supplied for the external_page option seems to be malformed ({err})");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    artist.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'external_page;
                    }
                }

                let message = "external_page must be provided as a field with a value, e.g. 'external_page: https://example.com'";
                let error = element_error_with_snippet(element, manifest_path, message);
                artist.manifest_errors.push(error);
            }
            "false_aliases" => 'false_aliases: {
                if let Ok(field) = element.as_field() {
                    if let Ok(items) = field.items() {
                        artist.false_aliases = items
                            .iter()
                            .filter_map(|item| item.value().map(|value| value.to_string()))
                            .collect();
                        break 'false_aliases;
                    }
                }

                let message = indoc!("
                    false_aliases needs to be provided as a field containing items, e.g.:

                    false_aliases:
                    - Alice feat. Bob
                    - Ailce
                ");
                let error = element_error_with_snippet(element, manifest_path, message);
                artist.manifest_errors.push(error);
            }
            "feeds" => 'feeds: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "all" => {
                                    artist.feeds.set_local(Feeds::ALL);
                                }
                                "atom" => {
                                    artist.feeds.set_local(Feeds::ATOM_ONLY);
                                }
                                "disabled" => {
                                    artist.feeds.set_local(Feeds::DISABLED);
                                }
                                "generic_rss" => {
                                    artist.feeds.set_local(Feeds::GENERIC_RSS_ONLY);
                                }
                                "media_rss" => {
                                    artist.feeds.set_local(Feeds::MEDIA_RSS_ONLY);
                                }
                                "podcast_rss" => {
                                    artist.feeds.set_local(Feeds::PODCAST_RSS_ONLY);
                                }
                                _ => {
                                    let message = "This feeds option was not recognized (supported values are 'all', 'atom', 'generic_rss', 'media_rss', 'podcast_rss' and 'disabled')";
                                    let error = element_error_with_snippet(element, manifest_path, message);
                                    artist.manifest_errors.push(error);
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
                                        artist.manifest_errors.push(error);
                                    }
                                }
                            }
                        }

                        artist.feeds.set_local(feeds);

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
                artist.manifest_errors.push(error);
            }
            "image" => 'image: {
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
                                            artist.manifest_errors.push(error);
                                        }

                                    }
                                }
                                _ => {
                                    let message = "The key/name of this attribute was not recognized, only 'description' and 'file' are recognized inside an image field";
                                    let error = element_error_with_snippet(element, manifest_path, message);
                                    artist.manifest_errors.push(error);
                                }
                            }
                        }

                        if let Some(path) = path_relative_to_catalog {
                            let obtained_image = cache.lock().unwrap().get_or_create_image(context, &path);
                            artist.image = Some(DescribedImage::new(description, obtained_image));
                        }

                        break 'image;
                    }
                }

                let message = "image needs to be provided as a field with attributes, e.g.:\n\nimage:\ndescription = Alice, looking amused\nfile = alice.jpg";
                let error = element_error_with_snippet(element, manifest_path, message);
                artist.manifest_errors.push(error);
            }
            "index_page" => {
                if element.is_flag() {
                    artist.index_page = true;
                } else {
                    let message = "index_page needs to be provided as a flag, that is, exactly as 'index_page' (without colon and without value)";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    artist.manifest_errors.push(error);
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
                                artist.manifest_errors.push(error);
                            } else {
                                match Url::parse(value) {
                                    Ok(_) => {
                                        let link = Link::url(value);
                                        artist.links.push(link);
                                    }
                                    Err(err) => {
                                        let message = formatdoc!(r##"
                                            The url supplied for the link seems to be malformed ({err}).
                                            Full urls (e.g. "https://example.com") and internal references (e.g. "#example") are supported.
                                        "##);
                                        let error = element_error_with_snippet(element, manifest_path, &message);
                                        artist.manifest_errors.push(error);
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
                                                    artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                other => {
                                    let message = format!("The attribute '{other}' is not recognized here (supported attributes are 'label', 'url' and 'verification'");
                                    let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                    artist.manifest_errors.push(error);
                                }
                            }
                        }

                        if let Some(url) = url {
                            if url.starts_with('#') {
                                if hidden || rel_me {
                                    let message = format!("For internal, anchor-only links the verification option is not supported, please remove it from your link to '{url}'.");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    artist.manifest_errors.push(error);
                                } else if label.is_none() {
                                    let message = formatdoc!(r#"
                                        For internal, anchor-only links it is mandatory to provide a label, therefore please provide one for your link to '{url}' like this:

                                        link:
                                        label = Some label
                                        url = {url}
                                    "#);
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    artist.manifest_errors.push(error);
                                } else {
                                    let link = Link::anchor(url, label.unwrap());
                                    artist.links.push(link);
                                }
                            } else {
                                let link = Link::full(hidden, label, rel_me, url);
                                artist.links.push(link);
                            }
                        } else {
                            let message = "The link option must supply an url attribute at least, e.g.:\n\nlink:\nurl = https://example.com";
                            let error = element_error_with_snippet(element, manifest_path, message);
                            artist.manifest_errors.push(error);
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
                artist.manifest_errors.push(error);
            }
            "m3u" => 'm3u: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "disabled" => artist.m3u.set_local(false),
                                "enabled" => artist.m3u.set_local(true),
                                _ => {
                                    let message = format!("The value '{value}' is not recognized for the m3u option, allowed values are 'enabled' and 'disabled'");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    artist.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'm3u;
                    }
                }

                let message = "m3u needs to be provided as a field with the value 'enabled' or 'disabled', e.g.: 'm3u: enabled'";
                let error = element_error_with_snippet(element, manifest_path, message);
                artist.manifest_errors.push(error);
            }
            "more" => {
                if let Ok(embed) = element.as_embed() {
                    if let Some(value) = embed.value() {
                        artist.more = Some(value.to_string());
                    } else {
                        artist.more = None;
                    }
                } else {
                    let message = "The 'more' option needs to be provided as an embed, e.g.:\n-- more\nA long-form 'more' text\n--more";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    artist.manifest_errors.push(error);
                }
            }
            "more_label" => 'more_label: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            artist.more_label.set_local(Some(value.to_string()));
                        }

                        break 'more_label;
                    }
                }

                let message = "more_label needs to be provided as a field with a value, e.g.: 'more_label: About'";
                let error = element_error_with_snippet(element, manifest_path, message);
                artist.manifest_errors.push(error);
            }
            "name" => 'name: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            artist.name = Some(value.to_string());
                        }

                        break 'name;
                    }
                }
                let message = "name needs to be provided as a field with a value, e.g.: 'name: Alice'";
                let error = element_error_with_snippet(element, manifest_path, message);
                artist.manifest_errors.push(error);
            }
            "offline" => {
                if element.is_flag() {
                    artist.offline = true;
                } else {
                    let message = "offline needs to be provided as a flag, that is, exactly as 'offline' (without colon and without value)";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    artist.manifest_errors.push(error);
                }
            }
            "permalink" => 'permalink: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match Permalink::new(value) {
                                Ok(permalink) => artist.permalink = Some(permalink),
                                Err(err) => {
                                    let message = format!("There is a problem with the permalink '{value}': {err}");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    artist.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'permalink;
                    }
                }

                let message = "permalink needs to be provided as a field with a value, e.g.: 'permalink: such-perma-wow'";
                let error = element_error_with_snippet(element, manifest_path, message);
                artist.manifest_errors.push(error);
            }
            "synopsis" => {
                if let Ok(embed) = element.as_embed() {
                    if let Some(value) = embed.value() {
                        let synopsis_chars = value.chars().count();

                        if synopsis_chars <= MAX_SYNOPSIS_CHARS {
                            let synopsis_escaped = html_escape_outside_attribute(value);
                            artist.synopsis = Some(synopsis_escaped);
                        } else {
                            let message = format!("Synopsis is too long ({synopsis_chars}/{MAX_SYNOPSIS_CHARS} characters)");
                            let error = element_error_with_snippet(element, manifest_path, &message);
                            artist.manifest_errors.push(error);
                        }
                    } else {
                        artist.synopsis = None;
                    }
                } else {
                    let message = "synopsis needs to be provided as an embed, e.g.:\n-- synopsis\nThis is a synopsis\n--synopsis";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    artist.manifest_errors.push(error);
                }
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
                                                artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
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
                                            artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                other => {
                                    let message = format!("The attribute '{other}' is not recognized here (supported attributes are 'accent_brightening', 'accent_chroma', 'accent_hue', 'background_alpha', 'background_image', 'base_chroma', 'base_hue' and 'dynamic_range')");
                                    let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                    artist.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'dark;
                    }
                }

                artist.theme.dark.set_local(paint);

                let message = indoc!("
                    theme.dark needs to be provided as a field with attributes, e.g.:

                    theme.dark:
                    base_chroma = 20
                    base_hue = 90
                    dynamic_range = 40
                ");
                let error = element_error_with_snippet(element, manifest_path, message);
                artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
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
                                            artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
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
                                                artist.manifest_errors.push(error);
                                            }
                                        }
                                    }
                                }
                                other => {
                                    let message = format!("The attribute '{other}' is not recognized here (supported attributes are 'accent_brightening', 'accent_chroma', 'accent_hue', 'background_alpha', 'background_image', 'base_chroma', 'base_hue' and 'dynamic_range')");
                                    let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                    artist.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'light;
                    }
                }

                artist.theme.light.set_local(paint);

                let message = indoc!("
                    theme.light needs to be provided as a field with attributes, e.g.:

                    theme.light:
                    base_chroma = 20
                    base_hue = 90
                    dynamic_range = 40
                ");
                let error = element_error_with_snippet(element, manifest_path, message);
                artist.manifest_errors.push(error);
            }
            "theme.mode" => 'mode: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match ThemeMode::from_key(value) {
                                Some(mode) => {
                                    artist.theme.mode.set_local(mode);
                                }
                                None => {
                                    let message = format!("Invalid theme.mode setting value '{value}' (supported values are 'adaptive', 'dark' and 'light')");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    artist.manifest_errors.push(error);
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
                artist.manifest_errors.push(error);
            }
            "theme.cover_generator" => 'cover_generator: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match CoverGenerator::from_key(value) {
                                Some(cover_generator) => {
                                    artist.theme.cover_generator.set_local(cover_generator);
                                }
                                None => {
                                    let supported = CoverGenerator::ALL_GENERATORS
                                        .map(|key| format!("'{key}'"))
                                        .join(", ");

                                    let message = format!("Invalid theme.cover_generator setting value '{value}' (supported values are {supported})");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    artist.manifest_errors.push(error);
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
                artist.manifest_errors.push(error);
            }
            "theme.round_corners" => 'round_corners: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "disabled" => {
                                    artist.theme.round_corners.set_local(false);
                                }
                                "enabled" => {
                                    artist.theme.round_corners.set_local(true);
                                }
                                _ => {
                                    let message = format!("Invalid round_corners setting value '{value}' (supported values are 'disabled' and 'enabled')");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    artist.manifest_errors.push(error);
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
                artist.manifest_errors.push(error);
            }
            "theme.system_font" => 'system_font: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "sans" => {
                                    artist.theme.font.set_local(ThemeFont::SystemSans);
                                }
                                "mono" => {
                                    artist.theme.font.set_local(ThemeFont::SystemMono);
                                }
                                _ => {
                                    let message = format!("Invalid system_font setting value '{value}' (supported values are 'sans' and 'mono')");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    artist.manifest_errors.push(error);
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
                artist.manifest_errors.push(error);
            }
            "theme.waveforms" => 'waveforms: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match Waveforms::from_key(value) {
                                Some(waveforms) => {
                                    artist.theme.waveforms.set_local(waveforms);
                                }
                                None => {
                                    let message = format!("Invalid waveforms setting value '{value}' (supported values are 'absolute', 'relative' and 'disabled')");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    artist.manifest_errors.push(error);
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
                artist.manifest_errors.push(error);
            }
            "unlisted" => {
                if element.is_flag() {
                    artist.unlisted = true;
                } else {
                    let message = "unlisted needs to be provided as a flag, that is, exactly as 'unlisted' (without colon and without value)";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    artist.manifest_errors.push(error);
                }
            }
            other => {
                let message = not_supported_error("artist.eno", other, ARTIST_OPTIONS);
                let error = element_error_with_snippet(element, manifest_path, &message);
                artist.manifest_errors.push(error);
            }
        }
    }

    Ok(())
}
