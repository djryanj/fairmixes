// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::io;
use std::path::Path;
use std::sync::Mutex;

use enolib::SectionElement;
use indoc::{formatdoc, indoc};

use faircamp_util::html_escape_outside_attribute;

use crate::{
    Cache,
    CacheOptimization,
    Catalog,
    Context,
    CoverGenerator,
    DescribedImage,
    Favicon,
    Feeds,
    Locale,
    Origin,
    PodcastCategory,
    Presentation,
    Scope,
    SiteAsset,
    SiteMetadata,
    SiteUrl,
    ThemeFont,
    ThemeMode,
    ThemePaint,
    Waveforms
};
use crate::util::uid;

use super::MAX_SYNOPSIS_CHARS;
use super::{
    attribute_error_with_snippet,
    element_error_with_snippet,
    item_error_with_snippet,
    not_supported_error,
    platform_printer
};

/// Options that exist only for the catalog manifest, or are handled in a
/// catalog-specific way in spite of existing on artist or release manifests
/// as well, are tracked here. This has to correspond 1:1 with the keys that
/// are matched against in `read_catalog_manifest`.
const CATALOG_OPTIONS: &[&str] = &[
    "*.presentation",
    "artist",
    "artist.presentation",
    "base_url",
    "cache_optimization",
    "copy_link",
    "embedding",
    "faircamp_signature",
    "favicon",
    "feature_support_artists",
    "feeds",
    "freeze_download_urls",
    "home_image",
    "label_mode",
    "language",
    "m3u",
    "multitrack.presentation",
    "opengraph",
    "podcast.categories",
    "podcast.explicit",
    "release_download_access",
    "release_downloads",
    "release_extras",
    "release_price",
    "rotate_download_urls",
    "show_support_artists",
    "site_assets",
    "site_metadata",
    "synopsis",
    "theme.cover_generator",
    "theme.dark.accent_brightening",
    "theme.dark.accent_chroma",
    "theme.dark.accent_hue",
    "theme.dark.background_alpha",
    "theme.dark.background_image",
    "theme.dark.base_chroma",
    "theme.dark.base_hue",
    "theme.dark.dynamic_range",
    "theme.light.accent_brightening",
    "theme.light.accent_chroma",
    "theme.light.accent_hue",
    "theme.light.background_alpha",
    "theme.light.background_image",
    "theme.light.base_chroma",
    "theme.light.base_hue",
    "theme.light.dynamic_range",
    "theme.mode",
    "theme.round_corners",
    "theme.system_font",
    "theme.waveforms",
    "title",
    "track_numbering",
    "track.presentation"
];

pub fn read_catalog_manifest(
    cache: &Mutex<Cache>,
    catalog: &mut Catalog,
    context: &Context,
    dir: &Path,
    manifest_path: &Path
) -> Result<(), io::Error> {
    let content = fs::read_to_string(manifest_path)?;

    let document = match enolib::parse_with_printer(&content, platform_printer()) {
        Ok(document) => document,
        Err(err) => {
            // TODO: enolib would benefit from snippet printing for parse errors - currently not supported
            let error = format!("Syntax error in {}:{} ({err})", manifest_path.display(), err.line);
            catalog.manifest_errors.push(error);
            return Ok(());
        }
    };

    for element in document.elements() {
        let (key, scope) = Scope::extract(element.key());

        if let Some(scope) = scope {
            read_scoped_prop(
                catalog,
                element,
                key,
                manifest_path,
                scope
            );
        } else {
            match key {
                "base_url" => 'base_url: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match SiteUrl::parse(value) {
                                    Ok(site_url) => catalog.base_url = Some(site_url),
                                    Err(err) => {
                                        let message = format!("The base_url setting value '{value}' is not a valid URL: {err}");
                                        let error = element_error_with_snippet(element, manifest_path, &message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            } else {
                                catalog.base_url = None;
                            }

                            break 'base_url;
                        }
                    }

                    let message = "base_url needs to be provided as a field with a value, e.g.: 'base_url: https://example.com'";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "cache_optimization" => 'cache_optimization: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match CacheOptimization::from_key(value) {
                                    Some(strategy) => {
                                        catalog.cache_optimization = strategy;
                                    }
                                    None => {
                                        let message = "This cache_optimization setting was not recognized (supported values are 'delayed', 'immediate', 'manual' and 'wipe')";
                                        let error = element_error_with_snippet(element, manifest_path, message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            break 'cache_optimization;
                        }
                    }

                    let message = "cache_optimization needs to be provided as a field with the value 'delayed', 'immediate', 'manual' or 'wipe', e.g.: 'cache_optimization: delayed'";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "copy_link" => 'copy_link: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match value {
                                    "enabled" => catalog.copy_link.set_local(true),
                                    "disabled" => catalog.copy_link.set_local(false),
                                    _ => {
                                        let message = "This copy_link setting was not recognized (supported values are 'enabled' and 'disabled')";
                                        let error = element_error_with_snippet(element, manifest_path, message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            break 'copy_link;
                        }
                    }

                    let message = "copy_link needs to be provided as a field with a value, e.g.: 'copy_link: disabled'";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "disable_clean_urls" => {
                    if element.is_flag() {
                        catalog.clean_urls = false;
                    } else {
                        let message = "disable_clean_urls needs to be provided as a flag, that is, exactly as 'disable_clean_urls' (without colon and without value)";
                        let error = element_error_with_snippet(element, manifest_path, message);
                        catalog.manifest_errors.push(error);
                    }
                }
                "embedding" => 'embedding: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match value {
                                    "disabled" => catalog.embedding.set_local(false),
                                    "enabled" => catalog.embedding.set_local(true),
                                    _ => {
                                        let message = format!("The value '{value}' is not recognized for the embedding option, allowed values are 'enabled' and 'disabled'");
                                        let error = element_error_with_snippet(element, manifest_path, &message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            break 'embedding;
                        }
                    }

                    let message = "embedding needs to be provided as a field with the value 'enabled' or 'disabled', e.g.: 'embedding: enabled'";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "faircamp_signature" => 'faircamp_signature: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match value {
                                    "disabled" => {
                                        catalog.faircamp_signature = false;
                                    }
                                    "enabled" => {
                                        catalog.faircamp_signature = true;
                                    }
                                    _ => {
                                        let message = "This faircamp_signature setting was not recognized (supported values are 'disabled' and 'enabled)";
                                        let error = element_error_with_snippet(element, manifest_path, message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            break 'faircamp_signature;
                        }
                    }

                    let message = "faircamp_signature needs to be provided as a field with the value 'disabled' or 'enabled', e.g.: 'faircamp_signature: disabled'";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "favicon" => 'favicon: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                if value == "none" {
                                    catalog.favicon = Favicon::None;
                                } else {
                                    let absolute_path = dir.join(value);
                                    if absolute_path.exists() {
                                        match Favicon::custom(absolute_path) {
                                            Ok(favicon) => catalog.favicon = favicon,
                                            Err(err) => {
                                                let error = element_error_with_snippet(element, manifest_path, &err);
                                                catalog.manifest_errors.push(error);
                                            }
                                        }
                                    } else {
                                        let message = format!("The referenced file {} was not found", absolute_path.display());
                                        let error = element_error_with_snippet(element, manifest_path, &message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            break 'favicon;
                        }
                    }

                    let message = "favicon needs to be provided as a field with a value (relative path to an .ico/.png file), e.g.: 'favicon: favicon.png'";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "feature_support_artists" => {
                    if element.is_flag() {
                        catalog.feature_support_artists = true;
                    } else {
                        let message = "feature_support_artists needs to be provided as a flag, that is, exactly as 'feature_support_artists' (without colon and without value)";
                        let error = element_error_with_snippet(element, manifest_path, message);
                        catalog.manifest_errors.push(error);
                    }
                }
                "feeds" => 'feeds: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match value {
                                    "all" => {
                                        catalog.feeds.set_local(Feeds::ALL);
                                    }
                                    "atom" => {
                                        catalog.feeds.set_local(Feeds::ATOM_ONLY);
                                    }
                                    "disabled" => {
                                        catalog.feeds.set_local(Feeds::DISABLED);
                                    }
                                    "generic_rss" => {
                                        catalog.feeds.set_local(Feeds::GENERIC_RSS_ONLY);
                                    }
                                    "media_rss" => {
                                        catalog.feeds.set_local(Feeds::MEDIA_RSS_ONLY);
                                    }
                                    "podcast_rss" => {
                                        catalog.feeds.set_local(Feeds::PODCAST_RSS_ONLY);
                                    }
                                    _ => {
                                        let message = "This feeds option was not recognized (supported values are 'all', 'atom', 'generic_rss', 'media_rss', 'podcast_rss' and 'disabled')";
                                        let error = element_error_with_snippet(element, manifest_path, message);
                                        catalog.manifest_errors.push(error);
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
                                            catalog.manifest_errors.push(error);
                                        }
                                    }
                                }
                            }

                            catalog.feeds.set_local(feeds);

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
                    catalog.manifest_errors.push(error);
                }
                "freeze_download_urls" => 'freeze_download_urls: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                catalog.url_salt = value.to_string();
                            }

                            break 'freeze_download_urls;
                        }
                    }

                    let message = "freeze_download_urls needs to be provided as a field with a value, e.g.: 'freeze_download_urls: April 2024'";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "home_image" => 'home_image: {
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
                                                catalog.manifest_errors.push(error);
                                            }

                                        }
                                    }
                                    _ => {
                                        let message = "The key/name of this attribute was not recognized, only 'description' and 'file' are recognized inside an home_image field";
                                        let error = element_error_with_snippet(element, manifest_path, message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            if let Some(path) = path_relative_to_catalog {
                                let image = cache.lock().unwrap().get_or_create_image(context, &path);
                                catalog.home_image = Some(DescribedImage::new(description, image));
                            }

                            break 'home_image;
                        }
                    }

                    let message = indoc!("
                        home_image needs to be provided as a field with attributes, e.g.:

                        home_image:
                        description = Alice, looking amused
                        file = alice.jpg
                    ");
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "label_mode" => {
                    if element.is_flag() {
                        catalog.label_mode = true;
                    } else {
                        let message = "label_mode needs to be provided as a flag, that is, exactly as 'label_mode' (without colon and without value)";
                        let error = element_error_with_snippet(element, manifest_path, message);
                        catalog.manifest_errors.push(error);
                    }
                }
                "language" => 'language: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                catalog.locale = Locale::from_code(value);
                            }

                            break 'language;
                        }
                    }

                    let message = "language needs to be provided as a field with a value, e.g.: 'language: fr'";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "m3u" => 'm3u: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match value {
                                    "catalog" => {
                                        // TODO: Soft/hard-deprecate with an error message that now you need
                                        // to use `m3u: enabled` paired with `m3u.propagate: disabled` (or something like this)
                                        catalog.m3u.set_local(true);
                                    }
                                    "disabled" => {
                                        catalog.m3u.set_local(false);
                                    }
                                    "enabled" => {
                                        catalog.m3u.set_local(true);
                                    }
                                    "releases" => {
                                        // TODO: Soft/hard-deprecate with an error message that now you need
                                        // to use `m3u: disabled` paired with `m3u.propagate: enabled` (or something like this)
                                        catalog.m3u.set_local(false);
                                    }
                                    _ => {
                                        let message = "This m3u setting was not recognized (supported values are 'catalog', 'disabled', 'enabled' and 'releases')";
                                        let error = element_error_with_snippet(element, manifest_path, message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            break 'm3u;
                        }
                    }

                    let message = "m3u needs to be provided as a field with the value 'catalog', 'disabled', 'enabled' or 'releases', e.g.: 'm3u: disable'";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "more" => {
                    if let Ok(embed) = element.as_embed() {
                        if let Some(value) = embed.value() {
                            catalog.more = Some(value.to_string());
                        } else {
                            catalog.more = None;
                        }
                    } else {
                        let message = indoc!("
                            The 'more' option needs to be provided as an embed, e.g.:

                            -- more
                            A long-form 'more' text
                            --more
                        ");
                        let error = element_error_with_snippet(element, manifest_path, message);
                        catalog.manifest_errors.push(error);
                    }
                }
                "opengraph" => 'opengraph: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match value {
                                    "disabled" => {
                                        catalog.opengraph.set_local(false);
                                    }
                                    "enabled" => {
                                        catalog.opengraph.set_local(true);
                                    }
                                    _ => {
                                        let message = "This opengraph setting was not recognized (supported values are 'disabled' and 'enabled)";
                                        let error = element_error_with_snippet(element, manifest_path, message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            break 'opengraph;
                        }
                    }

                    let message = "The opengraph option needs to be provided as a field with the value 'disabled' or 'enabled', e.g.: 'opengraph: disabled'";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "podcast.category" => 'category: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(attributes) = field.attributes() {
                            let mut category = None;
                            let mut subcategory = None;

                            for attribute in attributes {
                                match attribute.key() {
                                    "category" => {
                                        if let Some(value) = attribute.value() {
                                            category = Some(value.to_string());
                                        }
                                    }
                                    "subcategory" => {
                                        if let Some(value) = attribute.value() {
                                            subcategory = Some(value.to_string());
                                        }
                                    }
                                    _ => {
                                        let message = "The key/name of this attribute was not recognized, only 'category' and 'subcategory' are recognized inside a podcast.category field";
                                        let error = element_error_with_snippet(element, manifest_path, message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            if let Some(category) = category {
                                let mutation = |local: &mut Option<Vec<PodcastCategory>>| {
                                    let podcast_category = PodcastCategory::new(category, subcategory);

                                    if let Some(local) = local {
                                        local.push(podcast_category);
                                    } else {
                                        *local = Some(vec![podcast_category]);
                                    }
                                };

                                catalog.podcast.categories.mutate_local(mutation);
                            } else {
                                let message = indoc!("
                                    podcast.category needs to always at least specify a (top level) category, e.g.:

                                    podcast.category:
                                    category = Fiction
                                ");
                                let error = element_error_with_snippet(element, manifest_path, message);
                                catalog.manifest_errors.push(error);
                            }

                            break 'category;
                        }
                    }

                    let message = indoc!("
                        podcast.category needs to be provided as a field with attributes, e.g.:

                        podcast.category:
                        category = Fiction
                        subcategory = Drama
                    ");
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "podcast.explicit" => 'explicit: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match value {
                                    "true" => catalog.podcast.explicit.set_local(Some(true)),
                                    "false" => catalog.podcast.explicit.set_local(Some(false)),
                                    _ => {
                                        let message = "This podcast.explicit setting was not recognized (supported values are 'true' and 'false')";
                                        let error = element_error_with_snippet(element, manifest_path, message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            break 'explicit;
                        }
                    }

                    let message = "podcast.explicit needs to be provided as a field with a value, e.g.: 'podcast.explicit: false'";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "rotate_download_urls" => {
                    // TODO: Would make sense to report if both rotate_download_urls and
                    // freeze_download_urls are set (or the latter twice e.g.), as this
                    // could lead to unexpected, frustrating behavior for users (and it
                    // can happen by accident).
                    if element.is_flag() {
                        catalog.url_salt = uid();
                    } else {
                        let message = "rotate_download_urls needs to be provided as a flag, that is, exactly as 'rotate_download_urls' (without colon and without value)";
                        let error = element_error_with_snippet(element, manifest_path, message);
                        catalog.manifest_errors.push(error);
                    }
                }
                "show_support_artists" => {
                    if element.is_flag() {
                        catalog.show_support_artists = true;
                    } else {
                        let message = "show_support_artists needs to be provided as a flag, that is, exactly as 'show_support_artists' (without colon and without value)";
                        let error = element_error_with_snippet(element, manifest_path, message);
                        catalog.manifest_errors.push(error);
                    }
                }
                "site_assets" => 'site_assets: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                let absolute_path = dir.join(value);
                                if absolute_path.exists() {
                                    let site_asset = SiteAsset::new(absolute_path);
                                    catalog.site_assets.push(site_asset);
                                } else {
                                    let message = format!("The referenced file {} was not found", absolute_path.display());
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    catalog.manifest_errors.push(error);
                                }
                            }

                            break 'site_assets;
                        } else if let Ok(items) = field.items() {
                            catalog.site_assets.clear();

                            for item in items {
                                if let Some(value) = item.value() {
                                    let absolute_path = dir.join(value);
                                    if absolute_path.exists() {
                                        let site_asset = SiteAsset::new(absolute_path);
                                        catalog.site_assets.push(site_asset);
                                    } else {
                                        let message = format!("The referenced file {} was not found", absolute_path.display());
                                        let error = element_error_with_snippet(element, manifest_path, &message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            break 'site_assets;
                        }
                    }

                    let message = indoc!(r#"
                        site_assets needs to be provided as a field with a value or a field with items, for instance:

                        site_assets: custom.css

                        site_assets:
                        - custom.css
                        - custom.js
                    "#);
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "site_metadata" => 'site_metadata: {
                    if let Ok(embed) = element.as_embed() {
                        if let Some(value) = embed.value() {
                            match SiteMetadata::parse(value) {
                                Ok(site_metadata) => {
                                    catalog.site_metadata = Some(site_metadata);
                                }
                                Err(err) => {
                                    let message = format!("The given site_metadata has (an) issue(s): {err}");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    catalog.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'site_metadata;
                    }

                    let message = indoc!(r#"
                        site_metadata needs to be provided as an embed, for instance:

                        -- site_metadata
                        <link href="{{styles.css}}" rel="stylesheet">
                        -- site_metadata
                    "#);
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "synopsis" => {
                    if let Ok(embed) = element.as_embed() {
                        if let Some(value) = embed.value() {
                            let synopsis_chars = value.chars().count();

                            if synopsis_chars <= MAX_SYNOPSIS_CHARS {
                                let synopsis_escaped = html_escape_outside_attribute(value);
                                catalog.synopsis = Some(synopsis_escaped);
                            } else {
                                let message = format!("Synopsis is too long ({synopsis_chars}/{MAX_SYNOPSIS_CHARS} characters)");
                                let error = element_error_with_snippet(element, manifest_path, &message);
                                catalog.manifest_errors.push(error);
                            }
                        } else {
                            catalog.synopsis = None;
                        }
                    } else {
                        let message = indoc!("
                            synopsis needs to be provided as an embed, e.g.:

                            -- synopsis
                            This is a synopsis
                            --synopsis
                        ");
                        let error = element_error_with_snippet(element, manifest_path, message);
                        catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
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
                                                catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
                                                }
                                            }
                                        }
                                    }
                                    other => {
                                        let message = format!("The attribute '{other}' is not recognized here (supported attributes are 'accent_brightening', 'accent_chroma', 'accent_hue', 'background_alpha', 'background_image', 'base_chroma', 'base_hue' and 'dynamic_range')");
                                        let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            break 'dark;
                        }
                    }

                    catalog.theme.dark.set_local(paint);

                    let message = indoc!("
                        theme.dark needs to be provided as a field with attributes, e.g.:

                        theme.dark:
                        base_chroma = 20
                        base_hue = 90
                        dynamic_range = 40
                    ");
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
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
                                                catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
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
                                                    catalog.manifest_errors.push(error);
                                                }
                                            }
                                        }
                                    }
                                    other => {
                                        let message = format!("The attribute '{other}' is not recognized here (supported attributes are 'accent_brightening', 'accent_chroma', 'accent_hue', 'background_alpha', 'background_image', 'base_chroma', 'base_hue' and 'dynamic_range')");
                                        let error = attribute_error_with_snippet(attribute, manifest_path, &message);
                                        catalog.manifest_errors.push(error);
                                    }
                                }
                            }

                            break 'light;
                        }
                    }

                    catalog.theme.light.set_local(paint);

                    let message = indoc!("
                        theme.light needs to be provided as a field with attributes, e.g.:

                        theme.light:
                        base_chroma = 20
                        base_hue = 90
                        dynamic_range = 40
                    ");
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                "theme.mode" => 'mode: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match ThemeMode::from_key(value) {
                                    Some(mode) => {
                                        catalog.theme.mode.set_local(mode);
                                    }
                                    None => {
                                        let message = format!("Invalid theme.mode setting value '{value}' (supported values are 'adaptive', 'dark' and 'light')");
                                        let error = element_error_with_snippet(element, manifest_path, &message);
                                        catalog.manifest_errors.push(error);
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
                    catalog.manifest_errors.push(error);
                }
                "theme.cover_generator" => 'cover_generator: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match CoverGenerator::from_key(value) {
                                    Some(cover_generator) => {
                                        catalog.theme.cover_generator.set_local(cover_generator);
                                    }
                                    None => {
                                        let supported = CoverGenerator::ALL_GENERATORS
                                            .map(|key| format!("'{key}'"))
                                            .join(", ");

                                        let message = format!("Invalid theme.cover_generator setting value '{value}' (supported values are {supported})");
                                        let error = element_error_with_snippet(element, manifest_path, &message);
                                        catalog.manifest_errors.push(error);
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
                    catalog.manifest_errors.push(error);
                }
                "theme.round_corners" => 'round_corners: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match value {
                                    "disabled" => {
                                        catalog.theme.round_corners.set_local(false);
                                    }
                                    "enabled" => {
                                        catalog.theme.round_corners.set_local(true);
                                    }
                                    _ => {
                                        let message = format!("Invalid round_corners setting value '{value}' (supported values are 'disabled' and 'enabled')");
                                        let error = element_error_with_snippet(element, manifest_path, &message);
                                        catalog.manifest_errors.push(error);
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
                    catalog.manifest_errors.push(error);
                }
                "theme.system_font" => 'system_font: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match value {
                                    "sans" => {
                                        catalog.theme.font.set_local(ThemeFont::SystemSans);
                                    }
                                    "mono" => {
                                        catalog.theme.font.set_local(ThemeFont::SystemMono);
                                    }
                                    _ => {
                                        let message = format!("Invalid system_font setting value '{value}' (supported values are 'sans' and 'mono')");
                                        let error = element_error_with_snippet(element, manifest_path, &message);
                                        catalog.manifest_errors.push(error);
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
                    catalog.manifest_errors.push(error);
                }
                "theme.waveforms" => 'waveforms: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                match Waveforms::from_key(value) {
                                    Some(waveforms) => {
                                        catalog.theme.waveforms.set_local(waveforms);
                                    }
                                    None => {
                                        let message = format!("Invalid waveforms setting value '{value}' (supported values are 'absolute', 'relative' and 'disabled')");
                                        let error = element_error_with_snippet(element, manifest_path, &message);
                                        catalog.manifest_errors.push(error);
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
                    catalog.manifest_errors.push(error);
                }
                "title" => 'title: {
                    if let Ok(field) = element.as_field() {
                        if let Ok(result) = field.value() {
                            if let Some(value) = result {
                                catalog.set_title(value.to_string());
                            }

                            break 'title;
                        }
                    }

                    let message = "title needs to be provided as a field with a value, e.g.: 'title: My music'";
                    let error = element_error_with_snippet(element, manifest_path, message);
                    catalog.manifest_errors.push(error);
                }
                other => {
                    let message = not_supported_error("catalog.eno", other, CATALOG_OPTIONS);
                    let error = element_error_with_snippet(element, manifest_path, &message);
                    catalog.manifest_errors.push(error);
                }
            }
        }
    }

    Ok(())
}

fn read_scoped_prop(
    catalog: &mut Catalog,
    element: &Box<dyn SectionElement>,
    key: &str,
    manifest_path: &Path,
    scope: Scope
) {
    match key {
        "presentation" => 'presentation: {
            if let Ok(field) = element.as_field() {
                if let Ok(result) = field.value() {
                    if let Some(value) = result {
                        match value {
                            "album" => {
                                catalog.propagating_props.presentation.set(
                                    Origin::Catalog,
                                    scope,
                                    Presentation::Album
                                );
                            }
                            "podcast" => {
                                catalog.propagating_props.presentation.set(
                                    Origin::Catalog,
                                    scope,
                                    Presentation::Podcast
                                );
                            }
                            _ => {
                                let message = format!("This {scope}presentation setting was not recognized (supported values are 'album' and 'podcast')");
                                let error = element_error_with_snippet(element, manifest_path, &message);
                                catalog.manifest_errors.push(error);
                            }
                        }
                    }

                    break 'presentation;
                }
            }

            let message = format!("{scope}presentation needs to be provided as a field with a value, e.g.: '{scope}presentation: podcast'");
            let error = element_error_with_snippet(element, manifest_path, &message);
            catalog.manifest_errors.push(error);
        }
        other => {
            let message = not_supported_error("catalog.eno", other, CATALOG_OPTIONS);
            let error = element_error_with_snippet(element, manifest_path, &message);
            catalog.manifest_errors.push(error);
        }
    }
}
