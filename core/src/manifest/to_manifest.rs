// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{DateTime, NaiveDate, Utc};

use crate::{
    CacheOptimization,
    CoverGenerator,
    DownloadAccess,
    DownloadCodes,
    DownloadFormats,
    DownloadLink,
    EnabledBool,
    ExternalUrl,
    ExtraDownloads,
    Feeds,
    FilesystemSafeString,
    Flag,
    ImageDescription,
    ImageReference,
    Link,
    MultilineString,
    Permalink,
    PlatformIntegration,
    PodcastCategory,
    Presentation,
    Price,
    SiteAsset,
    SiteMetadata,
    SiteUrl,
    StreamingQuality,
    Synopsis,
    TagAgenda,
    ThemeFont,
    ThemeMode,
    ThemePaint,
    TrackNumbering,
    TrackOrder,
    UrlSeed,
    Waveforms,
    YesBool
};

/// We implement this for settings that we want to write back into a manifest.
/// In other words, the required `to_manifest` method turns the setting into
/// eno markup we can write to a manifest.
pub trait ToManifest {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String;
}

impl ToManifest for Flag {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        format!("{scope_prefix}{key}")
    }
}

impl ToManifest for CacheOptimization {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = self.key();
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for CoverGenerator {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = self.key();
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for DateTime<Utc> {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = self.to_rfc3339();
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for DownloadAccess {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = self.key();
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for DownloadCodes {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let mut out = format!("{scope_prefix}{key}:");

        for item in &**self {
            out.push_str(&format!("\n- {item}"));
        }

        out
    }
}

impl ToManifest for DownloadFormats {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        match self {
            DownloadFormats::Custom(download_formats) => {
                let mut out = format!("{scope_prefix}{key}:");

                for download_format in download_formats {
                    let string: &str = download_format.into();
                    out.push_str(&format!("\n- {string}"));
                }

                out
            }
            DownloadFormats::None => format!("{scope_prefix}{key}: none")
        }
    }
}

impl ToManifest for EnabledBool {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = if self.into() { "enabled" } else { "disabled" };
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for ExternalUrl {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        format!("{scope_prefix}{key}: {self}")
    }
}

impl ToManifest for ExtraDownloads {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let string: &str = self.into();
        format!("{scope_prefix}{key}: {string}")
    }
}

impl ToManifest for Feeds {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        match self {
            Feeds::All => format!("{scope_prefix}{key}: all"),
            Feeds::Custom(feeds) => {
                let mut out = format!("{scope_prefix}{key}:");

                for feed in feeds {
                    let string: &str = feed.into();
                    out.push_str(&format!("\n- {string}"));
                }

                out
            }
            Feeds::Disabled => format!("{scope_prefix}{key}: disabled"),
            Feeds::Media => format!("{scope_prefix}{key}: media"),
            Feeds::Podcast => format!("{scope_prefix}{key}: podcast"),
            Feeds::Textual => format!("{scope_prefix}{key}: textual")
        }
    }
}

impl ToManifest for FilesystemSafeString {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        format!("{scope_prefix}{key}: {self}")
    }
}

impl ToManifest for ImageDescription {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        match self {
            ImageDescription::Embed(content) => {
                let scoped_key = format!("{scope_prefix}{key}");
                let embed_sequence = enolib::escaped_embed_sequence(&scoped_key, content);

                format!("\
                    {embed_sequence}\n\
                    {content}\n\
                    {embed_sequence}\
                ")
            }
            ImageDescription::Field(content) => {
                format!("{scope_prefix}{key}: {content}")
            }
        }
    }
}

impl ToManifest for ImageReference {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let user_path = &self.user_path;
        format!("{scope_prefix}{key}: {user_path}")
    }
}

impl ToManifest for MultilineString {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let content = &self.content;
        let scoped_key = format!("{scope_prefix}{key}");

        let embed_sequence = enolib::escaped_embed_sequence(&scoped_key, content);

        format!("\
            {embed_sequence}\n\
            {content}\n\
            {embed_sequence}\
        ")
    }
}

impl ToManifest for NaiveDate {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = self.format("%Y-%m-%d");
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for Permalink {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = &self.value;
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for PlatformIntegration {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = self.key();
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for Presentation {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = self.key();
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for Price {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let user_representation = &self.user_representation;
        format!("{scope_prefix}{key}: {user_representation}")
    }
}

impl ToManifest for SiteMetadata {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let content = self.source_text();
        let scoped_key = format!("{scope_prefix}{key}");

        let embed_sequence = enolib::escaped_embed_sequence(&scoped_key, &content);

        format!("\
            {embed_sequence}\n\
            {content}\n\
            {embed_sequence}\
        ")
    }
}

impl ToManifest for SiteUrl {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let user_representation = &self.user_representation;
        format!("{scope_prefix}{key}: {user_representation}")
    }
}

impl ToManifest for StreamingQuality {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = self.key();
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for String {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        format!("{scope_prefix}{key}: {self}")
    }
}

impl ToManifest for Synopsis {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let content = &self.content;
        let scoped_key = format!("{scope_prefix}{key}");

        let embed_sequence = enolib::escaped_embed_sequence(&scoped_key, content);

        format!("\
            {embed_sequence}\n\
            {content}\n\
            {embed_sequence}\
        ")
    }
}

impl ToManifest for TagAgenda {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        match self {
            TagAgenda::Copy => format!("{scope_prefix}{key}: copy"),
            TagAgenda::Custom { album, album_artist, artist, image, title, track } => {
                let album_action: &str = album.into();
                let album_artist_action: &str = album_artist.into();
                let artist_action: &str = artist.into();
                let image_action: &str = image.into();
                let title_action: &str = title.into();
                let track_action: &str = track.into();

                format!("\
                    {scope_prefix}{key}:\n\
                    album = {album_action}\n\
                    album_artist = {album_artist_action}\n\
                    artist = {artist_action}\n\
                    image = {image_action}\n\
                    title = {title_action}\n\
                    track = {track_action}\
                ")
            }
            TagAgenda::Remove => format!("{scope_prefix}{key}: remove")
        }
    }
}

impl ToManifest for ThemeFont {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = self.key();
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for ThemeMode {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = self.key();
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for ThemePaint {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let mut out = format!("{scope_prefix}{key}:");

        if let Some(accent_brightening) = &self.accent_brightening {
            out.push_str(&format!("\naccent_brightening = {accent_brightening}"));
        }

        if let Some(accent_chroma) = &self.accent_chroma {
            out.push_str(&format!("\naccent_chroma = {accent_chroma}"));
        }

        if let Some(accent_hue) = &self.accent_hue {
            out.push_str(&format!("\naccent_hue = {accent_hue}"));
        }

        if let Some(background_alpha) = &self.background_alpha {
            out.push_str(&format!("\nbackground_alpha = {background_alpha}"));
        }

        if let Some(background_image) = &self.background_image {
            // TODO: Does not retain path as entered by user
            let path = &background_image.file_meta.path.to_string_lossy().to_string();
            out.push_str(&format!("\nbackground_image = {path}"));
        }

        if let Some(base_chroma) = &self.base_chroma {
            out.push_str(&format!("\nbase_chroma = {base_chroma}"));
        }

        if let Some(base_hue) = &self.base_hue {
            out.push_str(&format!("\nbase_hue = {base_hue}"));
        }

        if let Some(dynamic_range) = &self.dynamic_range {
            out.push_str(&format!("\ndynamic_range = {dynamic_range}"));
        }

        out
    }
}

impl ToManifest for TrackNumbering {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = self.key();
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for TrackOrder {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value: &str = self.key();
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for u32 {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        format!("{scope_prefix}{key}: {self}")
    }
}

impl ToManifest for UrlSeed {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = match self {
            UrlSeed::Fixed(seed) => seed,
            UrlSeed::Random => "rotate"
        };

        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for Vec<DownloadLink> {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let mut out = format!("{scope_prefix}{key}:");

        for download_link in self {
            let value: String = download_link.into();
            out.push_str(&format!("\n- {value}"));
        }

        out
    }
}

impl ToManifest for Vec<Link> {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let mut out = format!("{scope_prefix}{key}:");

        for link in self {
            let value: String = link.into();
            out.push_str(&format!("\n- {value}"));
        }

        out
    }
}

impl ToManifest for Vec<PodcastCategory> {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let mut out = format!("{scope_prefix}{key}:");

        for podcast_category in self {
            let podcast_category_string: String = podcast_category.into();
            out.push_str(&format!("\n- {podcast_category_string}"));
        }

        out
    }
}

impl ToManifest for Vec<SiteAsset> {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let mut out = format!("{scope_prefix}{key}:");

        for site_asset in self {
            let user_path = &site_asset.user_path;
            out.push_str(&format!("\n- {user_path}"));
        }

        out
    }
}

impl ToManifest for Vec<String> {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let mut out = format!("{scope_prefix}{key}:");

        for item in self {
            out.push_str(&format!("\n- {item}"));
        }

        out
    }
}

impl ToManifest for Waveforms {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = self.key();
        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for YesBool {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = if self.into() { "yes" } else { "no" };
        format!("{scope_prefix}{key}: {value}")
    }
}
