// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::NaiveDate;

use crate::{
    CacheOptimization,
    CoverGenerator,
    DescribedImage,
    DownloadAccess,
    DownloadCodes,
    DownloadFormat,
    DownloadLinks,
    ExtraDownloads,
    Favicon,
    Feeds,
    Flag,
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
    Waveforms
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

// TODO: We might need to differentiate between different
// serialization formats for bool (e.g. "yes/no" vs. "enabled/disabled")
// but this could nicely be done by replacing bool with custom types like
// YesNo::Yes|No or EnabledDisabled::Enabled|Disabled (proper name needed of course)
impl ToManifest for bool {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = if *self { "enabled" } else { "disabled" };
        format!("{scope_prefix}{key}: {value}")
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

impl ToManifest for Favicon {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let value = match self {
            Favicon::None => String::from("none"),
            // TODO: We lose the relative path on reading, need to keep it
            Favicon::Custom { absolute_path, .. } => absolute_path.to_string_lossy().to_string(),
            // TODO: This is not covered on the reading side because we previously
            // didn't need it.
            Favicon::Default => unreachable!()
        };

        format!("{scope_prefix}{key}: {value}")
    }
}

impl ToManifest for DescribedImage {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let mut out = format!("{scope_prefix}{key}:");

        if let Some(description) = &self.description {
            out.push_str(&format!("\ndescription = {description}"));
        }

        let user_path = &self.user_path;
        out.push_str(&format!("\nfile = {user_path}"));

        out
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

impl ToManifest for DownloadLinks {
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

impl ToManifest for ExtraDownloads {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        // TODO: This does not retain the original user input, probably
        // refactor as enum that does.
        match (self.bundled, self.separate) {
            (true, true) => {
                format!("\
                    {scope_prefix}{key}:\n\
                    - bundled\n\
                    - separate\
                ")
            }
            (true, false) => format!("{scope_prefix}{key}: bundled"),
            (false, true) => format!("{scope_prefix}{key}: separate"),
            (false, false) => format!("{scope_prefix}{key}: disabled")
        }
    }
}

// TODO: For types like Feeds/Link we always know the key,
// so we could for instance introduce a differentation in traits
// between "KeyedToManifest" and "ToManifest" (at some point)
impl ToManifest for Feeds {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        // TODO: We lose the exact mapping between what's in the manifest
        // and what we store in Feeds at runtime. It would make sense to
        // turn Feeds into a proper enum that lets us retain this information,
        // but first see how the graphical interface will represent it because
        // that will inform the decision greatly too.
        if !self.any_requested() {
            format!("{scope_prefix}{key}: disabled")
        } else {
            let mut out = format!("{scope_prefix}{key}:");

            if self.atom {
                out.push_str(&format!("\n- atom"));
            }

            if self.generic_rss {
                out.push_str(&format!("\n- generic_rss"));
            }

            if self.media_rss {
                out.push_str(&format!("\n- media_rss"));
            }

            if self.podcast_rss {
                out.push_str(&format!("\n- podcast_rss"));
            }

            out
        }
    }
}

impl ToManifest for Link {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        match self {
            Link::Anchor { id, label } => {
                format!("\
                    {scope_prefix}{key}:\n\
                    label = {label}\n\
                    url = {id}
                ")
            }
            Link::Full { hidden, label, rel_me, url } => {
                if label.is_none() && !hidden && !rel_me {
                    format!("{scope_prefix}{key}: {url}")
                } else {
                    let mut out = format!("{scope_prefix}{key}:");

                    if let Some(label) = label {
                        out.push_str(&format!("\nlabel = {label}"));
                    }

                    out.push_str(&format!("\nurl = {url}"));

                    if *rel_me {
                        if *hidden {
                            out.push_str("\nverification = rel-me-hidden");
                        } else {
                            out.push_str("\nverification = rel-me");
                        }
                    }

                    out
                }
            }
        }
    }
}

impl ToManifest for MultilineString {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let content = &self.content;

        // TODO: Escape key when key line collides with a line in the content
        format!("\
            -- {scope_prefix}{key}\n\
            {content}\n\
            -- {scope_prefix}{key}\
        ")
    }
}

impl ToManifest for NaiveDate {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        // TODO: Check if format string is correct
        let value = self.format("%Y-%M-%D");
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

impl ToManifest for PodcastCategory {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let category = &self.category;

        let mut out = format!("\
            {scope_prefix}{key}:\n\
            category = {category}\
        ");

        if let Some(subcategory) = &self.subcategory {
            out.push_str(&format!("\nsubcategory = {subcategory}"));
        }

        out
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
        // TODO: Do we still need the normalized formatting routine?
        // let currency_code = &self.currency_code;
        // let start = self.range.start;
        // let end = self.range.end;

        // let value = if start == end {
        //     start.to_string()
        // } else if end == f32::INFINITY {
        //     format!("{start}+")
        // } else {
        //     format!("{start}-{end}")
        // };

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
        let content = &self.tokens
            .iter()
            .map(|token| token.source_text())
            .collect::<Vec<_>>()
            .join("");

        // TODO: Escape key when key line collides with a line in the content
        format!("\
            -- {scope_prefix}{key}\n\
            {content}\n\
            -- {scope_prefix}{key}\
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

        // TODO: Escape key when key line collides with a line in the content
        format!("\
            -- {scope_prefix}{key}\n\
            {content}\n\
            -- {scope_prefix}{key}\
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
        let mut out = format!("{scope_prefix}{key}");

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

impl ToManifest for Vec<DownloadFormat> {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        let mut out = format!("{scope_prefix}{key}:");

        for download_format in self {
            let audio_format = download_format.as_audio_format();
            let key = audio_format.key();

            out.push_str(&format!("\n- {key}"));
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
            // TODO: We lose the relative path as given by the user when we
            // read it, so we need to store that from now on so we can write
            // it back.
            let path = site_asset.path.display();

            out.push_str(&format!("\n- {path}"));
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

impl ToManifest for u32 {
    fn to_manifest(
        &self,
        key: &str,
        scope_prefix: &str
    ) -> String {
        format!("{scope_prefix}{key}: {self}")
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
