// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::NaiveDate;
use enolib::RootElement;
use indoc::formatdoc;
use url::Url;

use crate::{
    CacheOptimization,
    CoverGenerator,
    DerivedScope,
    DownloadAccess,
    DownloadCodes,
    DownloadFormat,
    DownloadLinks,
    ExtraDownloads,
    Feeds,
    Link,
    Permalink,
    PlatformIntegration,
    PodcastCategory,
    Presentation,
    Price,
    Scope,
    SiteMetadata,
    SiteUrl,
    StreamingQuality,
    Synopsis,
    TagAgenda,
    ThemeFont,
    ThemeMode,
    TrackNumbering,
    Waveforms
};

use super::{
    CustomMessageData,
    Flag,
    InvalidOptionError,
    MultilineString
};

pub trait FromManifest where Self: Sized {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<Self, InvalidOptionError>;
}

impl FromManifest for CacheOptimization {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<CacheOptimization, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match CacheOptimization::try_from(value) {
                        Ok(cache_optimization) => return Ok(cache_optimization),
                        Err(()) => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &[
                                    "default",
                                    "delayed",
                                    "immediate",
                                    "manual",
                                    "wipe"
                                ]
                            });
                        }
                    }
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with the value 'delayed', 'immediate', 'manual' or 'wipe', e.g.:

                {scope}{key}: delayed
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for Flag {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<Flag, InvalidOptionError> {
        if element.is_flag() {
            return Ok(Flag)
        } else {
            Err(InvalidOptionError::NoFlag)
        }
    }
}

impl FromManifest for bool {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<bool, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match value {
                        "enabled" => return Ok(true),
                        "disabled" => return Ok(false),
                        _ => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &["enabled", "disabled"]
                            });
                        }
                    }
                }
            }
        }

        // TODO: Implement
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for CoverGenerator {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<CoverGenerator, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match CoverGenerator::try_from(value) {
                        Ok(cover_generator) => return Ok(cover_generator),
                        Err(()) => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &CoverGenerator::ALL_KEYS
                            });
                        }
                    }
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            let example_option = CoverGenerator::ALL_KEYS[0];
            let options = CoverGenerator::ALL_KEYS
                .iter()
                .map(|key| format!("'{key}'"))
                .collect::<Vec<_>>()
                .join(", ");

            formatdoc!("
                {scope}{key} needs to be provided as a field with a value, e.g.:

                {scope}{key}: {example_option}

                The available options are {options}
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for DownloadAccess {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<DownloadAccess, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match DownloadAccess::try_from(value) {
                        Ok(download_access) => return Ok(download_access),
                        Err(()) => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &["code", "disabled", "external", "free", "paycurtain"]
                            });
                        }
                    }
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with a value, e.g.:

                {scope}{key}: code

                (The available options are 'code', 'disabled', 'external', 'free' and 'paycurtain')
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for DownloadCodes {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<DownloadCodes, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(items) = field.items() {
                let vec = items
                    .iter()
                    .filter_map(|item| {
                        item
                            .value()
                            .map(|value| {
                                if DownloadCodes::validate_single(value) {
                                    Ok(value.to_string())
                                } else {
                                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                        let value = data.string();
                                        format!("The code {value} contains prohibited characters. Use only the characters A-z, a-z, 0-9, dashes (-) and underscores (_).")
                                    }

                                    let data = CustomMessageData::String(value.to_string());

                                    return Err(InvalidOptionError::CustomMessage { data, message });
                                }
                            })
                    })
                    .collect::<Result<_, _>>()?;

                let download_codes = DownloadCodes(vec);
                return Ok(download_codes);
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with items, e.g.:

                {scope}{key}:
                - subscriber_pass_bronze
                - subscriber_pass_silver
            ")
        }

        Err(InvalidOptionError::NoFieldWithItems { examples })
    }
}

impl FromManifest for DownloadLinks {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<DownloadLinks, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(items) = field.items() {
                let vec = items
                    .iter()
                    .filter_map(|item| {
                        item
                            .value()
                            .map(|value| {
                                match DownloadLinks::validate_single(value) {
                                    Ok(()) => Ok(value.to_string()),
                                    Err(err) => {
                                        fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                            let err = data.string();

                                            formatdoc!(r##"
                                                The download url supplied seems to be malformed ({err}).
                                                Only full urls (e.g. "https://example.com") are supported.
                                            "##)
                                        }
                                        let data = CustomMessageData::String(err);

                                        return Err(InvalidOptionError::CustomMessage { data, message });
                                    }
                                }
                            })
                    })
                    .collect::<Result<_, _>>()?;

                let download_links = DownloadLinks(vec);
                return Ok(download_links);
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with items, e.g.:

                {scope}{key}:
                - https://example.com/download/album-x/
                - https://example.com/download/full-collection/
            ")
        }

        Err(InvalidOptionError::NoFieldWithItems { examples })
    }
}

impl FromManifest for ExtraDownloads {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<ExtraDownloads, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match value {
                        "bundled" => return Ok(ExtraDownloads::BUNDLED),
                        "disabled" => return Ok(ExtraDownloads::DISABLED),
                        "separate" => return Ok(ExtraDownloads::SEPARATE),
                        _ => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &["bundled", "disabled", "separate"]
                            });
                        }
                    }
                }
            } else if let Ok(items) = field.items() {
                let mut extra_downloads = ExtraDownloads::DISABLED;

                for item in items {
                    match item.value() {
                        Some("bundled") => extra_downloads.bundled = true,
                        Some("disabled") => extra_downloads = ExtraDownloads::DISABLED,
                        Some("separate") => extra_downloads.separate = true,
                        Some(_) => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &["bundled", "disabled", "separate"]
                            });
                        }
                        None => ()
                    }
                }

                return Ok(extra_downloads);
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided either as a field with a value (e.g. '{key}: disabled') or as a field with items, e.g.:

                {scope}{key}:
                - bundled
                - separate

                (The available options are 'bundled', 'disabled' and 'separate')
            ")
        }

        // TODO: Actually "NoFieldWithValueOrFieldWithAttributes", follow up
        // with this topic/design question in general
        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for Feeds {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<Feeds, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match value {
                        "all" => {
                            return Ok(Feeds::ALL);
                        }
                        "atom" => {
                            return Ok(Feeds::ATOM_ONLY);
                        }
                        "disabled" => {
                            return Ok(Feeds::DISABLED);
                        }
                        "generic_rss" => {
                            return Ok(Feeds::GENERIC_RSS_ONLY);
                        }
                        "media_rss" => {
                            return Ok(Feeds::MEDIA_RSS_ONLY);
                        }
                        "podcast_rss" => {
                            return Ok(Feeds::PODCAST_RSS_ONLY);
                        }
                        _ => {
                            // TODO: BadAttribute variant?
                            // Originally this was:
                            // let message = format!(This feeds option was not recognized (supported values are 'all', 'atom', 'generic_rss', 'media_rss', 'podcast_rss' and 'disabled');
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &["all", "atom", "generic_rss", "media_rss", "podcast_rss", "disabled"]
                            });
                        }
                    }
                }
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
                                return Err(InvalidOptionError::BadValue {
                                    allowed_values: &["all", "atom", "generic_rss", "media_rss", "podcast_rss", "disabled"]
                                });
                            }
                        }
                    }
                }

                return Ok(feeds);
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided either as a field with a value (e.g. '{scope}{key}: all', with available options being 'all', 'atom', 'generic_rss', 'media_rss', 'podcast_rss' and 'disabled') or as a field with items, e.g.:

                {scope}{key}:
                - media_rss
                - podcast_rss

                (available options here being: 'atom', 'generic_rss', 'media_rss' and 'podcast_rss')
            ")
        }

        // TODO: Actually "NoFieldWithValueOrFieldWithAttributes", follow up
        // with this topic/design question in general
        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for Link {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<Link, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    if value.starts_with('#') {
                        fn message(data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                            let value = data.string();

                            // TODO: Translation PoC? (at least the general scaffolding, need not translate everything yet)
                            formatdoc!(r#"
                                For internal, anchor-only links it is mandatory to provide a label, therefore please use the extended form as a field with attributes, e.g.:

                                {scope}{key}:
                                label = Some label
                                url = {value}
                            "#)
                        }

                        let data = CustomMessageData::String(value.into());

                        return Err(InvalidOptionError::CustomMessage { data, message });
                    } else {
                        match Url::parse(value) {
                            Ok(_) => {
                                let link = Link::url(value);
                                return Ok(link);
                            }
                            Err(err) => {
                                fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                    let err = data.string();

                                    formatdoc!(r##"
                                        The url supplied for the link seems to be malformed ({err}).
                                        Full urls (e.g. "https://example.com") and internal references (e.g. "#example") are supported.
                                    "##)
                                }

                                let data = CustomMessageData::String(err.to_string());

                                return Err(InvalidOptionError::CustomMessage { data, message });
                            }
                        }
                    }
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
                                                fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                                    let err = data.string();

                                                    formatdoc!(r##"
                                                        The url supplied for the link seems to be malformed ({err}).
                                                        Full urls (e.g. "https://example.com") and internal references (e.g. "#example") are supported.
                                                    "##)
                                                }

                                                let data = CustomMessageData::String(err.to_string());

                                                return Err(InvalidOptionError::CustomMessage { data, message });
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
                                            fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                                let value = data.string();

                                                format!("The verification attribute value '{value}' is not recognized, allowed are 'rel-me' and 'rel-me-hidden'")
                                            }

                                            let data = CustomMessageData::String(value.into());

                                            return Err(InvalidOptionError::CustomMessage { data, message });
                                        }
                                    }
                                }
                            }
                            _ => {
                                // TODO: BadAttribute variant?
                                // Originally this was:
                                // let message = format!("The attribute '{other}' is not recognized here (supported attributes are 'label', 'url' and 'verification'");
                                return Err(InvalidOptionError::BadValue {
                                    allowed_values: &["label", "url", "verification"]
                                });
                            }
                        }
                    }

                    if let Some(url) = url {
                        if url.starts_with('#') {
                            if hidden || rel_me {
                                fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                    let url = data.string();
                                    format!("For internal, anchor-only links the verification option is not supported, please remove it from your link to '{url}'.")
                                }

                                let data = CustomMessageData::String(url.into());

                                return Err(InvalidOptionError::CustomMessage { data, message });
                            } else if label.is_none() {
                                fn message(data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                                    let url = data.string();
                                    formatdoc!(r#"
                                        For internal, anchor-only links it is mandatory to provide a label, therefore please use the extended form as a field with attributes, e.g.:

                                        {scope}{key}:
                                        label = Some label
                                        url = {url}
                                    "#)
                                }

                                let data = CustomMessageData::String(url.into());

                                return Err(InvalidOptionError::CustomMessage { data, message });
                            } else {
                                let link = Link::anchor(url, label.unwrap());
                                return Ok(link);
                            }
                        } else {
                            let link = Link::full(hidden, label, rel_me, url);
                            return Ok(link);
                        }
                    } else {
                        fn message(_data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                            formatdoc!(r#"
                                The link option must supply an url attribute at least, e.g.:

                                {scope}{key}:
                                url = https://example.com
                            "#)
                        }

                        let data = CustomMessageData::None;

                        return Err(InvalidOptionError::CustomMessage { data, message });
                    }
                }
            }
        }

        // TODO: Implement
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoFieldWithAttributes { examples })
    }
}

impl FromManifest for MultilineString {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<MultilineString, InvalidOptionError> {
        if let Ok(field) = element.as_embed() {
            // TODO: We could think about supporting empty embeds
            // as a valid in-between state (we register it but in-between
            // it does not produce a value either). Think through.
            if let Some(value) = field.value() {
                let multitline_string = MultilineString::new(value);

                return Ok(multitline_string)
            }
        }

        // TODO: Implement
        // TODO: We won't be able to give usecase-specific examples here because
        // we lack the context ("Is this a string that goes into the xxx
        // option? Or is it a string that goes into a yyy option?") Maybe
        // we can still extend our abstractions/generics to somehow allow this
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoEmbed { examples })
    }
}

impl FromManifest for SiteMetadata {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<SiteMetadata, InvalidOptionError> {
        if let Ok(field) = element.as_embed() {
            if let Some(value) = field.value() {
                match SiteMetadata::parse(value) {
                    Ok(site_metadata) => {
                        return Ok(site_metadata);
                    }
                    Err(err) => {
                        fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                            let err = data.string();
                            format!("The given site_metadata has (an) issue(s): {err}")
                        }

                        let data = CustomMessageData::String(err.to_string());

                        return Err(InvalidOptionError::CustomMessage { data, message });
                    }
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be provided as an embed, for instance:

                -- {scope}{key}
                <link href="{{styles.css}}" rel="stylesheet">
                -- {scope}{key}
            "#)
        }

        Err(InvalidOptionError::NoEmbed { examples })
    }
}

impl FromManifest for NaiveDate {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<NaiveDate, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match NaiveDate::parse_from_str(value, "%Y-%m-%d") {
                        Ok(date) => return Ok(date),
                        Err(err) => {
                            fn message(data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                                let err = data.string();

                                formatdoc!(r#"
                                    {scope}date needs to be supplied in a YYYY-MM-DD format, e.g.:

                                    {scope}{key}: 1999-12-31

                                    The date supplied was malformed ({err}).
                                "#)
                            }

                            let data = CustomMessageData::String(err.to_string());

                            return Err(InvalidOptionError::CustomMessage { data, message });
                        }
                    }
                }
            }
        }

        // TODO: Implement
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for Permalink {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<Permalink, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match Permalink::new(value) {
                        Ok(permalink) => return Ok(permalink),
                        Err(valid_suggestion) => {
                            fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                let (invalid_permalink, valid_suggestion) = data.double_string();
                                formatdoc!("'{invalid_permalink}' is not a valid permalink, an allowed version would be '{valid_suggestion}'")
                            }

                            let data = CustomMessageData::DoubleString((
                                value.to_string(),
                                valid_suggestion.to_string()
                            ));

                            return Err(InvalidOptionError::CustomMessage { data, message });
                        }
                    }
                }
            }
        }

        // TODO: Implement
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for PlatformIntegration {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<PlatformIntegration, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match PlatformIntegration::try_from(value) {
                        Ok(platform_integration) => return Ok(platform_integration),
                        Err(()) => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &PlatformIntegration::ALL_KEYS
                            });
                        }
                    }
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            let example_option = PlatformIntegration::ALL_KEYS[0];
            let options = PlatformIntegration::ALL_KEYS
                .iter()
                .map(|key| format!("'{key}'"))
                .collect::<Vec<_>>()
                .join(", ");

            formatdoc!("
                {scope}{key} needs to be provided as a field with a value, e.g.:

                {scope}{key}: {example_option}

                The available options are {options}
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for PodcastCategory {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<PodcastCategory, InvalidOptionError> {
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
                            // TODO: BadAttribute variant?
                            // Originally this was:
                            // let message = format!(The key/name of this attribute was not recognized, only 'category' and 'subcategory' are recognized inside a podcast.category field);
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &["category", "subcategory"]
                            });
                        }
                    }
                }

                if let Some(category) = category {
                    let podcast_category = PodcastCategory::new(category, subcategory);

                    return Ok(podcast_category);
                } else {
                    fn message(_data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                        formatdoc!(r#"
                            {scope}{key} needs to always at least specify a (top level) category, e.g.:

                            {scope}{key}:
                            category = Fiction
                        "#)
                    }

                    let data = CustomMessageData::None;

                    return Err(InvalidOptionError::CustomMessage { data, message });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with attributes, e.g.:

                {scope}{key}:
                category = Fiction
                subcategory = Drama
            ")
        }

        Err(InvalidOptionError::NoFieldWithAttributes { examples })
    }
}

impl FromManifest for Presentation {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<Presentation, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match Presentation::try_from(value) {
                        Ok(presentation) => return Ok(presentation),
                        Err(()) => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &["album", "podcast"]
                            });
                        }
                    }
                }
            }
        }

        // TODO: Implement
        // let message = "presentation needs to be provided as a field with a value, e.g.: 'presentation: podcast'";
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for Price {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<Price, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match Price::try_from(value) {
                        Ok(price) => return Ok(price),
                        Err(err) => {
                            fn message(data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                                let err = data.string();

                                formatdoc!(r#"
                                    {scope}price needs to be provided with a currency and price (range) value, e.g.:

                                    {scope}{key}: USD 0+
                                    {scope}{key}: 3.50 GBP
                                    {scope}{key}: INR 230+
                                    {scope}{key}: JPY 400-800

                                    The price supplied was invalid ({err}).
                                "#)
                            }

                            let data = CustomMessageData::String(err.to_string());

                            return Err(InvalidOptionError::CustomMessage { data, message });
                        }
                    }
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be provided as a field with a value, e.g.:

                {scope}{key}: USD 0+
                {scope}{key}: 3.50 GBP
                {scope}{key}: INR 230+
                {scope}{key}: JPY 400-800
            "#)
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for SiteUrl {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<SiteUrl, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match SiteUrl::parse(value) {
                        Ok(site_url) => return Ok(site_url),
                        Err(err) => {
                            fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                let err = data.string();
                                formatdoc!(r##"
                                    The url supplied for base_url seems to be malformed ({err}).
                                    Only full urls (e.g. "https://example.com") are supported.
                                "##)
                            }

                            let data = CustomMessageData::String(err.to_string());

                            return Err(InvalidOptionError::CustomMessage { data, message });
                        }
                    }
                }
            }
        }

        // TODO: Implement
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for StreamingQuality {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<StreamingQuality, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match StreamingQuality::try_from(value) {
                        Ok(streaming_quality) => return Ok(streaming_quality),
                        Err(err) => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &StreamingQuality::ALL_KEYS
                            });
                        }
                    }
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            let example_key = StreamingQuality::ALL_KEYS[0];
            let options = StreamingQuality::ALL_KEYS
                .iter()
                .map(|key| format!("'{key}'"))
                .collect::<Vec<_>>()
                .join(", ");

            formatdoc!(r#"
                {scope}{key} needs to be supplied as a field with a value, e.g.:

                {scope}{key}: {example_key}

                The available options are {options}
            "#)
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for String {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<String, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    return Ok(value.to_string())
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            let example_value = match (key, &**scope) {
                ("name", _) => "Alice",
                ("title", Scope::Catalog) => "Catalog title",
                ("title", Scope::Multitrack) => "Album title",
                ("title", Scope::Track) => "Track title",
                _ => "Example"
            };

            formatdoc!(r#"
                {scope}{key} needs to be supplied as a field with a value e.g.:

                {scope}{key}: {example_value}
            "#)
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for Synopsis {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<Synopsis, InvalidOptionError> {
        if let Ok(field) = element.as_embed() {
            // TODO: We could think about supporting empty embeds
            // as a valid in-between state (we register it but in-between
            // it does not produce a value either). Think through.
            if let Some(value) = field.value() {
                match Synopsis::try_from(value) {
                    Ok(synopsis) => return Ok(synopsis),
                    Err(chars_count) => {
                        fn message(data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                            let chars_count = data.usize();
                            let max_chars = Synopsis::MAX_CHARS;

                            format!("{scope}{key} may use a maximum of {max_chars} characters, but {chars_count} characters were encountered")
                        }

                        let data = CustomMessageData::Usize(chars_count);

                        return Err(InvalidOptionError::CustomMessage { data, message });
                    }
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be supplied as an embed, e.g.:

                -- {scope}{key}
                Example synopsis text
                -- {scope}{key}
            "#)
        }

        Err(InvalidOptionError::NoEmbed { examples })
    }
}

impl FromManifest for TagAgenda {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<TagAgenda, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match value {
                        "copy" => return Ok(TagAgenda::Copy),
                        "normalize" => return Ok(TagAgenda::normalize()),
                        "remove" => return Ok(TagAgenda::Remove),
                        _ => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &["copy", "normalize", "remove"]
                            });
                        }
                    }
                }
            } else if let Ok(attributes) = field.attributes() {
                let mut tag_agenda = TagAgenda::Remove;

                for attribute in attributes {
                    if let Some(value) = attribute.value() {
                        if let Err(err) = tag_agenda.set(attribute.key(), value) {
                            fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                // TODO: Improve/follow up
                                let err = data.string();
                                err.to_string()
                            }

                            let data = CustomMessageData::String(err.to_string());

                            return Err(InvalidOptionError::CustomMessage { data, message });
                        }
                    }
                }

                return Ok(tag_agenda);
            }
        }

        // TODO: Implement
        // let message = "tags needs to be provided either as a field with a value (allowed are 'copy', 'normalize' and 'remove') - e.g.: 'tags: copy' - or as a field with attributes, e.g.:\n\ntags:\ntitle = copy\nartist = rewrite\nalbum_artist = remove";
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for ThemeFont {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<ThemeFont, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match ThemeFont::try_from(value) {
                        Ok(theme_font) => return Ok(theme_font),
                        Err(()) => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &ThemeFont::ALL_KEYS
                            });
                        }
                    }
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            let example_option = ThemeFont::ALL_KEYS[0];
            let options = ThemeFont::ALL_KEYS
                .iter()
                .map(|key| format!("'{key}'"))
                .collect::<Vec<_>>()
                .join(", ");

            formatdoc!("
                {scope}{key} needs to be provided as a field with a value, e.g.:

                {scope}{key}: {example_option}

                The available options are {options}
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for ThemeMode {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<ThemeMode, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match ThemeMode::try_from(value) {
                        Ok(theme_mode) => return Ok(theme_mode),
                        Err(()) => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &["adaptive", "dark", "light"]
                            });
                        }
                    }
                }
            }
        }

        // TODO: Implement
        // let message = indoc!("
        //     theme.mode needs to be provided as a field, e.g.:

        //     theme.mode: adaptive
        // ");
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for TrackNumbering {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<TrackNumbering, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match TrackNumbering::try_from(value) {
                        Ok(track_numbering) => return Ok(track_numbering),
                        Err(()) => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &TrackNumbering::ALL_KEYS
                            });
                        }
                    }
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            let example_option = TrackNumbering::ALL_KEYS[0];
            let options = TrackNumbering::ALL_KEYS
                .iter()
                .map(|key| format!("'{key}'"))
                .collect::<Vec<_>>()
                .join(", ");

            formatdoc!("
                {scope}{key} needs to be provided as a field with a value, e.g.:

                {scope}{key}: {example_option}

                The available options are {options}
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for u32 {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<u32, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match value.parse() {
                        Ok(number) => return Ok(number),
                        Err(err) => {
                            fn message(data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                                let err = data.string();

                                formatdoc!(r#"
                                    {scope}{key} needs to be supplied as a number, e.g.:

                                    {scope}{key}: 13

                                    The supplied value was not a number ({err}).
                                "#)
                            }

                            let data = CustomMessageData::String(err.to_string());

                            return Err(InvalidOptionError::CustomMessage { data, message });
                        }
                    }
                }
            }
        }

        // TODO: Implement
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for Vec<DownloadFormat> {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<Vec<DownloadFormat>, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(items) = field.items() {
                let vec = items
                    .iter()
                    .filter_map(|item| {
                        item
                            .value()
                            .map(|value| {
                                match DownloadFormat::from_key(value) {
                                    Some(format) => Ok(format),
                                    None => {
                                        // TODO: BadItem variant?
                                        // Originally this was:
                                        //    let message = format!("The download format '{value}' is not supported (All available formats: 'aac', 'aiff', 'alac', 'flac', 'mp3', 'ogg_vorbis', 'opus', 'opus_48', 'opus_96', 'opus_128' and 'wav')");
                                        Err(InvalidOptionError::BadValue {
                                            allowed_values: &["aac", "aiff", "alac", "flac", "mp3", "ogg_vorbis", "opus", "opus_48", "opus_96", "opus_128", "wav"]
                                        })
                                    }
                                }
                            })
                    })
                    .collect::<Result<Vec<_>, _>>()?;

                return Ok(vec);
            }
        }

        // TODO: Implement
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoFieldWithItems { examples })
    }
}

impl FromManifest for Vec<String> {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<Vec<String>, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(items) = field.items() {
                let vec = items
                    .iter()
                    .filter_map(|item| item.value().map(|value| value.to_string()))
                    .collect();

                return Ok(vec);
            }
        }

        // TODO: Implement here and elsewhere
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoFieldWithItems { examples })
    }
}

impl FromManifest for Waveforms {
    fn from_manifest(
        element: &dyn RootElement
    ) -> Result<Waveforms, InvalidOptionError> {
        if let Ok(field) = element.as_field() {
            if let Ok(result) = field.value() {
                if let Some(value) = result {
                    match Waveforms::try_from(value) {
                        Ok(waveforms) => return Ok(waveforms),
                        Err(()) => {
                            return Err(InvalidOptionError::BadValue {
                                allowed_values: &["absolute", "relative", "disabled"]
                            });
                        }
                    }
                }
            }
        }

        // TODO: Implement
        // let message = formatdoc!("
        //     theme.waveforms needs to be provided as a field, e.g.:

        //     theme.waveforms: absolute
        // ");
        fn examples(_key: &str, _scope: &DerivedScope) -> String {
            format!("")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}
