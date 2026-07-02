// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{DateTime, NaiveDate, Utc};
use enolib::Element;
use indoc::formatdoc;

use crate::{
    CacheOptimization,
    CoverGenerator,
    DerivedScope,
    DownloadAccess,
    DownloadCodes,
    DownloadFormat,
    DownloadFormats,
    DownloadLink,
    EnabledBool,
    ExternalUrl,
    ExtraDownloads,
    Feed,
    Feeds,
    FilesystemSafeString,
    Link,
    Permalink,
    PlatformIntegration,
    PodcastCategory,
    Presentation,
    Price,
    Retag,
    Scope,
    SiteMetadata,
    SiteUrl,
    StreamingQuality,
    Synopsis,
    TagMode,
    ThemeFont,
    ThemeMode,
    TrackNumbering,
    TrackOrder,
    UrlSeed,
    Visibility,
    Waveforms,
    YesBool
};

use super::{
    CustomMessageData,
    Flag,
    ImageDescription,
    InvalidOptionError,
    MultilineString
};

pub trait FromManifest where Self: Sized {
    fn from_manifest(
        element: &Element
    ) -> Result<Self, InvalidOptionError>;
}

impl FromManifest for CacheOptimization {
    fn from_manifest(
        element: &Element
    ) -> Result<CacheOptimization, InvalidOptionError> {
        if let Some(value) = element.field_value() {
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

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with the value 'delayed', 'immediate', 'manual' or 'wipe', e.g.:

                {scope}{key}: delayed
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for EnabledBool {
    fn from_manifest(
        element: &Element
    ) -> Result<EnabledBool, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            return EnabledBool::try_from(value)
                .map_err(|allowed_keys| {
                    InvalidOptionError::BadValue {
                        allowed_values: allowed_keys
                    }
                });
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with the value 'enabled' or 'disabled', e.g.:

                {scope}{key}: enabled
                {scope}{key}: disabled
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for Flag {
    fn from_manifest(
        element: &Element
    ) -> Result<Flag, InvalidOptionError> {
        if element.is_flag() {
            return Ok(Flag)
        } else {
            Err(InvalidOptionError::NoFlag)
        }
    }
}

impl FromManifest for CoverGenerator {
    fn from_manifest(
        element: &Element
    ) -> Result<CoverGenerator, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match CoverGenerator::try_from(value) {
                Ok(cover_generator) => return Ok(cover_generator),
                Err(()) => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &CoverGenerator::ALL_KEYS
                    });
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

impl FromManifest for DateTime<Utc> {
    fn from_manifest(
        element: &Element
    ) -> Result<DateTime<Utc>, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match DateTime::parse_from_rfc3339(value) {
                Ok(date) => return Ok(date.into()),
                Err(err) => {
                    fn message(data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                        let err = data.string();

                        formatdoc!(r#"
                            {scope}{key} needs to be supplied as a RFC 3339 date-and-time string, e.g.:

                            {scope}{key}: 1996-12-19T16:39:57-08:00

                            The date supplied was malformed ({err}).
                        "#)
                    }

                    let data = CustomMessageData::String(err.to_string());

                    return Err(InvalidOptionError::CustomMessage { data, message });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be provided as a field with a value, for instance:

                {scope}{key}: 1996-12-19T16:39:57-08:00
            "#)
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for DownloadAccess {
    fn from_manifest(
        element: &Element
    ) -> Result<DownloadAccess, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match DownloadAccess::try_from(value) {
                Ok(download_access) => return Ok(download_access),
                Err(()) => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &["code", "disabled", "external", "free", "paycurtain"]
                    });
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
        element: &Element
    ) -> Result<DownloadCodes, InvalidOptionError> {
        if let Some(values) = element.item_values() {
            let vec = values
                .map(|value| {
                    if DownloadCodes::validate_single(value) {
                        Ok(value.to_string())
                    } else {
                        fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                            let value = data.string();
                            format!("The code {value} contains prohibited characters. Use only the characters A-z, a-z, 0-9, dashes (-) and underscores (_).")
                        }

                        let data = CustomMessageData::String(value.to_string());

                        Err(InvalidOptionError::CustomMessage { data, message })
                    }
                })
                .collect::<Result<_, _>>()?;

            let download_codes = DownloadCodes(vec);
            return Ok(download_codes);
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

impl FromManifest for DownloadFormats {
    fn from_manifest(
        element: &Element
    ) -> Result<DownloadFormats, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            return DownloadFormats::try_from(value)
                .map_err(|allowed_keys| {
                    InvalidOptionError::BadValue {
                        allowed_values: allowed_keys
                    }
                });
        } else if let Some(values) = element.item_values() {
            let mut download_formats = Vec::new();

            for value in values {
                match DownloadFormat::try_from(value) {
                    Ok(download_format) => {
                        if !download_formats.contains(&download_format) {
                            download_formats.push(download_format);
                        }
                    }
                    Err(allowed_keys) => {
                        let error = InvalidOptionError::BadValue {
                            allowed_values: allowed_keys
                        };

                        return Err(error);
                    }
                }
            }

            return Ok(download_formats.into());
        }

        fn message(_data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be supplied in one of two forms:

                1. A field with the value 'none':

                {scope}{key}: none

                2. A field with a list of formats (All available formats: 'aac', 'aiff', 'alac', 'flac', 'mp3', 'ogg_vorbis', 'opus_48', 'opus_96', 'opus_128', 'original' and 'wav'), e.g.:

                {scope}{key}:
                - mp3
                - opus_128

                {scope}{key}:
                - flac
            "#)
        }

        let data = CustomMessageData::None;

        Err(InvalidOptionError::CustomMessage { data, message })
    }
}

impl FromManifest for ExternalUrl {
    fn from_manifest(
        element: &Element
    ) -> Result<ExternalUrl, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            return ExternalUrl::try_from(value)
                .map_err(|err| {
                    fn message(data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                        let err = data.string();

                        formatdoc!(r##"
                            The url supplied for {scope}{key} seems to be malformed ({err}).
                            Only full urls (e.g. "https://example.com") are supported.
                        "##)
                    }

                    let data = CustomMessageData::String(err.to_string());

                    InvalidOptionError::CustomMessage { data, message }
                });
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be provided as a field with a URL value, for instance:

                {scope}{key}: https://example.com
            "#)
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for ExtraDownloads {
    fn from_manifest(
        element: &Element
    ) -> Result<ExtraDownloads, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match ExtraDownloads::try_from(value) {
                Ok(extra_downloads) => return Ok(extra_downloads),
                Err(()) => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &["bundled", "bundled+separate", "disabled", "separate"]
                    });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with a value, e.g.:

                {scope}{key}: bundled
                {scope}{key}: separate
                {scope}{key}: bundled+separate
                {scope}{key}: disabled

                (The available options are 'bundled', 'bundled+separate', 'disabled' and 'separate')
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for Feeds {
    fn from_manifest(
        element: &Element
    ) -> Result<Feeds, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            return Feeds::try_from(value)
                .map_err(|available_keys| {
                    InvalidOptionError::BadValue {
                        allowed_values: available_keys
                    }
                });
        } else if let Some(values) = element.item_values() {
            let mut feeds = Vec::new();

            for value in values {
                match Feed::try_from(value) {
                    Ok(feed) => {
                        if !feeds.contains(&feed) {
                            feeds.push(feed);
                        }
                    }
                    Err(allowed_keys) => {
                        let error = InvalidOptionError::BadValue {
                            allowed_values: allowed_keys
                        };

                        return Err(error);
                    }
                }
            }

            return Ok(feeds.into());
        }

        fn message(_data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be supplied in one of two forms:

                1. A field with the value 'all', 'disabled', 'media', 'podcast', or 'textual', e.g.:

                {scope}{key}: podcast

                2. A field with a list of feed types (Available types: 'atom', 'media_rss', 'plain_rss' and 'podcast_rss'), e.g.:

                {scope}{key}:
                - atom
                - podcast_rss

                {scope}{key}:
                - media_rss
            "#)
        }

        let data = CustomMessageData::None;

        Err(InvalidOptionError::CustomMessage { data, message })
    }
}

impl FromManifest for FilesystemSafeString {
    fn from_manifest(
        element: &Element
    ) -> Result<FilesystemSafeString, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            return FilesystemSafeString::try_from(value)
                .map_err(|valid_suggestion| {
                    fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                        let (invalid_string, valid_suggestion) = data.double_string();
                        formatdoc!("'{invalid_string}' is not safe for use in the filesystem, an allowed version would be '{valid_suggestion}'")
                    }

                    let data = CustomMessageData::DoubleString((
                        value.to_string(),
                        valid_suggestion.to_string()
                    ));

                    InvalidOptionError::CustomMessage { data, message }
                });
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be provided as a field with a value, for instance:

                {scope}{key}: Example
            "#)
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for ImageDescription {
    fn from_manifest(
        element: &Element
    ) -> Result<ImageDescription, InvalidOptionError> {
        if let Some(value) = element.embed_value() {
            let image_description = ImageDescription::Embed(value.to_string());
            return Ok(image_description);
        } else if let Some(value) = element.field_value() {
            let image_description = ImageDescription::Field(value.to_string());
            return Ok(image_description);
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be provided as an embed or a field with a value.

                For longer and/or multiline descriptions use an embed, for example:

                -- {scope}{key}
                A photograph separated into two planes:
                Closely, in the foreground, an old lady, smiling into the camera.
                At some distance, in the background, an unrecognizable mechanical contraption.
                -- {scope}{key}

                For short, single-line descriptions you can use a field with a value, for example:

                {scope}{key}: A photograph of a cat, tiptoeing over modular synthesizer panels
            "#)
        }

        Err(InvalidOptionError::NoEmbed { examples })
    }
}

impl FromManifest for MultilineString {
    fn from_manifest(
        element: &Element
    ) -> Result<MultilineString, InvalidOptionError> {
        // TODO: We could think about supporting empty embeds
        // as a valid in-between state (we register it but in-between
        // it does not produce a value either). Think through.
        if let Some(value) = element.embed_value() {
            let multiline_string = MultilineString::new(value);
            return Ok(multiline_string);
        }

        // TODO: We won't be able to give usecase-specific examples here because
        // we lack the context ("Is this a string that goes into the xxx
        // option? Or is it a string that goes into a yyy option?") Maybe
        // we can still extend our abstractions/generics to somehow allow this
        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be provided as an embed, for instance:

                -- {scope}{key}
                Content that can span
                any number of lines
                ...
                -- {scope}{key}
            "#)
        }

        Err(InvalidOptionError::NoEmbed { examples })
    }
}

impl FromManifest for NaiveDate {
    fn from_manifest(
        element: &Element
    ) -> Result<NaiveDate, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match NaiveDate::parse_from_str(value, "%Y-%m-%d") {
                Ok(date) => return Ok(date),
                Err(err) => {
                    fn message(data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                        let err = data.string();

                        formatdoc!(r#"
                            {scope}{key} needs to be supplied in a YYYY-MM-DD format, e.g.:

                            {scope}{key}: 1999-12-31

                            The date supplied was malformed ({err}).
                        "#)
                    }

                    let data = CustomMessageData::String(err.to_string());

                    return Err(InvalidOptionError::CustomMessage { data, message });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be provided as a field with a value, for instance:

                {scope}{key}: 1999-12-31
            "#)
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for Permalink {
    fn from_manifest(
        element: &Element
    ) -> Result<Permalink, InvalidOptionError> {
        if let Some(value) = element.field_value() {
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

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be provided as a field with a value, for instance:

                {scope}{key}: example-permalink
            "#)
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for PlatformIntegration {
    fn from_manifest(
        element: &Element
    ) -> Result<PlatformIntegration, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match PlatformIntegration::try_from(value) {
                Ok(platform_integration) => return Ok(platform_integration),
                Err(()) => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &PlatformIntegration::ALL_KEYS
                    });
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

impl FromManifest for Presentation {
    fn from_manifest(
        element: &Element
    ) -> Result<Presentation, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match Presentation::try_from(value) {
                Ok(presentation) => return Ok(presentation),
                Err(()) => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &["album", "podcast"]
                    });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with the value 'album' or 'podcast', e.g.:

                {scope}{key}: album
                {scope}{key}: podcast
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for Price {
    fn from_manifest(
        element: &Element
    ) -> Result<Price, InvalidOptionError> {
        if let Some(value) = element.field_value() {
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

impl FromManifest for Retag {
    fn from_manifest(
        element: &Element
    ) -> Result<Retag, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match Retag::try_from(value) {
                Ok(tag_action) => return Ok(tag_action),
                _ => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &Retag::ALL_KEYS
                    });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with the value 'auto', 'copy' or 'omit', e.g.:

                {scope}{key}: override
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for SiteMetadata {
    fn from_manifest(
        element: &Element
    ) -> Result<SiteMetadata, InvalidOptionError> {
        if let Some(value) = element.embed_value() {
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

impl FromManifest for SiteUrl {
    fn from_manifest(
        element: &Element
    ) -> Result<SiteUrl, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match SiteUrl::parse(value) {
                Ok(site_url) => return Ok(site_url),
                Err(err) => {
                    fn message(data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                        let err = data.string();

                        formatdoc!(r##"
                            The url supplied for {scope}{key} seems to be malformed ({err}).
                            Only full urls (e.g. "https://example.com") are supported.
                        "##)
                    }

                    let data = CustomMessageData::String(err.to_string());

                    return Err(InvalidOptionError::CustomMessage { data, message });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be provided as a field with a URL value, for instance:

                {scope}{key}: https://example.com
            "#)
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for StreamingQuality {
    fn from_manifest(
        element: &Element
    ) -> Result<StreamingQuality, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match StreamingQuality::try_from(value) {
                Ok(streaming_quality) => return Ok(streaming_quality),
                Err(()) => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &StreamingQuality::ALL_KEYS
                    });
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
        element: &Element
    ) -> Result<String, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            return Ok(value.to_string())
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
        element: &Element
    ) -> Result<Synopsis, InvalidOptionError> {
        // TODO: We could think about supporting empty embeds
        // as a valid in-between state (we register it but in-between
        // it does not produce a value either). Think through.
        if let Some(value) = element.embed_value() {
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

impl FromManifest for TagMode {
    fn from_manifest(
        element: &Element
    ) -> Result<TagMode, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match TagMode::try_from(value) {
                Ok(tag_action) => return Ok(tag_action),
                _ => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &TagMode::ALL_KEYS
                    });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with the value 'copy', 'remove' or 'rewrite', e.g.:

                {scope}{key}: rewrite
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for ThemeFont {
    fn from_manifest(
        element: &Element
    ) -> Result<ThemeFont, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match ThemeFont::try_from(value) {
                Ok(theme_font) => return Ok(theme_font),
                Err(()) => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &ThemeFont::ALL_KEYS
                    });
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
        element: &Element
    ) -> Result<ThemeMode, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match ThemeMode::try_from(value) {
                Ok(theme_mode) => return Ok(theme_mode),
                Err(()) => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &["adaptive", "dark", "light"]
                    });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with the value 'adaptive', 'dark' or 'light', e.g.:

                {scope}{key}: dark
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for TrackNumbering {
    fn from_manifest(
        element: &Element
    ) -> Result<TrackNumbering, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match TrackNumbering::try_from(value) {
                Ok(track_numbering) => return Ok(track_numbering),
                Err(()) => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &TrackNumbering::ALL_KEYS
                    });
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

impl FromManifest for TrackOrder {
    fn from_manifest(
        element: &Element
    ) -> Result<TrackOrder, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match TrackOrder::try_from(value) {
                Ok(track_numbering) => return Ok(track_numbering),
                Err(()) => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &TrackOrder::ALL_KEYS
                    });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            let example_option = TrackOrder::ALL_KEYS[0];
            let options = TrackOrder::ALL_KEYS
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
        element: &Element
    ) -> Result<u32, InvalidOptionError> {
        if let Some(value) = element.field_value() {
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

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be supplied as a field with a numerical value, e.g.:

                {scope}{key}: 13
            "#)
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for UrlSeed {
    fn from_manifest(
        element: &Element
    ) -> Result<UrlSeed, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            let url_seed = UrlSeed::from(value);
            return Ok(url_seed);
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!(r#"
                {scope}{key} needs to be supplied as a field with a value.

                To set a custom, static seed provide an arbitrary string:
                {scope}{key}: correct-horse-battery-staple
                {scope}{key}: 2026-04

                To automatically rotate the seed on each build use the 'rotate' keyword:
                {scope}{key}: rotate
            "#)
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for Vec<DownloadLink> {
    fn from_manifest(
        element: &Element
    ) -> Result<Vec<DownloadLink>, InvalidOptionError> {
        if let Some(values) = element.item_values() {
            let links = values
                .map(|value| {
                   match DownloadLink::parse(value) {
                        Some(link) => Ok(link),
                        None => {
                            fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                let value = data.string();

                                formatdoc!(r##"
                                    No valid url target was found in the supplied download link declaration "{value}".

                                    Valid targets are full urls only (e.g. "https://example.com").

                                    Some valid examples:
                                    - Link Text https://example.com
                                    - https://example.com

                                    Link labels can also be put after the target:
                                    - https://example.com Link Text
                                "##)
                            }

                            let data = CustomMessageData::String(value.to_string());

                            Err(InvalidOptionError::CustomMessage { data, message })
                        }
                    }
                })
                .collect::<Result<_, _>>()?;

            return Ok(links);
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with items, e.g.:

                {scope}{key}:
                - Album https://shop.example.com/album/
                - Entire collection https://shop.example.com/entire-collection/
            ")
        }

        Err(InvalidOptionError::NoFieldWithAttributes { examples })
    }
}

impl FromManifest for Vec<Link> {
    fn from_manifest(
        element: &Element
    ) -> Result<Vec<Link>, InvalidOptionError> {
        if let Some(values) = element.item_values() {
            let links = values
                .map(|value| {
                   match Link::parse(value) {
                        Some(link) => Ok(link),
                        None => {
                            fn message(data: &CustomMessageData, _key: &str, _scope: &DerivedScope) -> String {
                                let value = data.string();

                                formatdoc!(r##"
                                    No valid target was found in the supplied link declaration "{value}".

                                    Valid targets are full urls (e.g. "https://example.com") and internal references (e.g. "#example").

                                    Some valid examples:
                                    - Link Text https://example.com
                                    - https://example.com
                                    - Link Text #anchor
                                    - #anchor

                                    Link labels can also be put after the target:
                                    - https://example.com Link Text
                                    - #anchor Link Text
                                "##)
                            }

                            let data = CustomMessageData::String(value.to_string());

                            Err(InvalidOptionError::CustomMessage { data, message })
                        }
                    }
                })
                .collect::<Result<_, _>>()?;

            return Ok(links);
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with items, e.g.:

                {scope}{key}:
                - Link Text https://example.com
                - Link Text #anchor
                - https://example.com
            ")
        }

        Err(InvalidOptionError::NoFieldWithAttributes { examples })
    }
}

impl FromManifest for Vec<PodcastCategory> {
    fn from_manifest(
        element: &Element
    ) -> Result<Vec<PodcastCategory>, InvalidOptionError> {
        if let Some(values) = element.item_values() {
            let vec = values
                .map(|value| {
                    match PodcastCategory::try_from(value) {
                        Ok(podcast_category) => Ok(podcast_category),
                        Err(()) => {
                            fn message(data: &CustomMessageData, key: &str, scope: &DerivedScope) -> String {
                                let value = data.string();

                                formatdoc!(r#"
                                    Each podcast category in {scope}{key} needs to supply a top level category and optionally a subcategory, e.g.:

                                    {scope}{key}:
                                    - Arts
                                    - Fiction > Drama

                                    Your input {value} contained two category/subcategory separators ('>'), therefore it could not be parsed.
                                "#)
                            }

                            let data = CustomMessageData::String(value.to_string());

                            Err(InvalidOptionError::CustomMessage { data, message })
                        }
                    }
                })
                .collect::<Result<_, _>>()?;

            return Ok(vec);
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with items, e.g.:

                {scope}{key}:
                - Arts
                - Fiction > Drama
            ")
        }

        Err(InvalidOptionError::NoFieldWithItems { examples })
    }
}

impl FromManifest for Vec<String> {
    fn from_manifest(
        element: &Element
    ) -> Result<Vec<String>, InvalidOptionError> {
        if let Some(values) = element.item_values() {
            let vec = values
                .map(|value| value.to_string())
                .collect();

            return Ok(vec);
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with items, e.g.:

                {scope}{key}:
                - Example item
                - Another example item
            ")
        }

        Err(InvalidOptionError::NoFieldWithItems { examples })
    }
}

impl FromManifest for Visibility {
    fn from_manifest(
        element: &Element
    ) -> Result<Visibility, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            return Visibility::try_from(value)
                .map_err(|allowed_keys| {
                    InvalidOptionError::BadValue {
                        allowed_values: allowed_keys
                    }
                });
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            let example_option = Visibility::ALL_KEYS[0];
            let options = Visibility::ALL_KEYS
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

impl FromManifest for Waveforms {
    fn from_manifest(
        element: &Element
    ) -> Result<Waveforms, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            match Waveforms::try_from(value) {
                Ok(waveforms) => return Ok(waveforms),
                Err(()) => {
                    return Err(InvalidOptionError::BadValue {
                        allowed_values: &["absolute", "relative", "disabled"]
                    });
                }
            }
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with the value 'absolute', 'relative' or 'disabled', e.g.:

                {scope}{key}: relative
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}

impl FromManifest for YesBool {
    fn from_manifest(
        element: &Element
    ) -> Result<YesBool, InvalidOptionError> {
        if let Some(value) = element.field_value() {
            return YesBool::try_from(value)
                .map_err(|allowed_keys| {
                    InvalidOptionError::BadValue {
                        allowed_values: allowed_keys
                    }
                });
        }

        fn examples(key: &str, scope: &DerivedScope) -> String {
            formatdoc!("
                {scope}{key} needs to be provided as a field with the value 'yes' or 'no', e.g.:

                {scope}{key}: yes
                {scope}{key}: no
            ")
        }

        Err(InvalidOptionError::NoFieldWithValue { examples })
    }
}
