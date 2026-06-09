// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{DateTime, NaiveDate, Utc};
use slint::SharedString;

use faircamp_core::{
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

pub trait ToEditor {
    fn to_editor(&self) -> SharedString;
}

// TODO: Soon-ish decide if we want to reactivate the SettingVecString
// thing, otherwise remove this and everything else that is attached
pub trait ToEditorVecString {
    fn to_editor_vec_string(&self) -> Vec<SharedString>;
}

impl ToEditorVecString for Vec<String> {
    fn to_editor_vec_string(&self) -> Vec<SharedString> {
        self
            .iter()
            .map(|string| string.into())
            .collect::<Vec<_>>()
    }
}

impl ToEditor for CoverGenerator {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToEditor for DateTime<Utc> {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.to_rfc3339())
    }
}

impl ToEditor for DownloadAccess {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToEditor for DownloadCodes {
    fn to_editor(&self) -> SharedString {
        self.0
            .iter()
            .map(|string| string.to_string())
            .collect::<Vec<_>>()
            .join("\n")
            .into()
    }
}

impl ToEditor for DownloadFormats {
    fn to_editor(&self) -> SharedString {
        match self {
            DownloadFormats::Custom(download_formats) => {
                download_formats
                    .iter()
                    .map(|download_format| download_format.into())
                    .collect::<Vec<&str>>()
                    .join(",")
                    .into()
            }
            DownloadFormats::None => SharedString::from("none")
        }
    }
}

impl ToEditor for EnabledBool {
    fn to_editor(&self) -> SharedString {
        match self {
            EnabledBool::Disabled => SharedString::from("disabled"),
            EnabledBool::Enabled => SharedString::from("enabled")
        }
    }
}

impl ToEditor for ExternalUrl {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.as_str())
    }
}

impl ToEditor for ExtraDownloads {
    fn to_editor(&self) -> SharedString {
        let string: &str = self.into();
        SharedString::from(string)
    }
}

impl ToEditor for Feeds {
    fn to_editor(&self) -> SharedString {
        match self {
            Feeds::All => SharedString::from("all"),
            Feeds::Custom(feeds) => {
                feeds
                    .iter()
                    .map(|feed| feed.into())
                    .collect::<Vec<&str>>()
                    .join(",")
                    .into()
            }
            Feeds::Disabled => SharedString::from("disabled"),
            Feeds::Media => SharedString::from("media"),
            Feeds::Podcast => SharedString::from("podcast"),
            Feeds::Textual => SharedString::from("textual")
        }
    }
}

impl ToEditor for FilesystemSafeString {
    fn to_editor(&self) -> SharedString {
        SharedString::from(&**self)
    }
}

impl ToEditor for Flag {
    fn to_editor(&self) -> SharedString {
        SharedString::from("checked")
    }
}

impl ToEditor for ImageDescription {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.content().as_str())
    }
}

impl ToEditor for ImageReference {
    fn to_editor(&self) -> SharedString {
        SharedString::from(&self.user_path)
    }
}

impl ToEditor for MultilineString {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.content.as_str())
    }
}

impl ToEditor for NaiveDate {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.format("%Y-%m-%d").to_string())
    }
}

impl ToEditor for Permalink {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.value.as_str())
    }
}

impl ToEditor for PlatformIntegration {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToEditor for Presentation {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToEditor for Price {
    fn to_editor(&self) -> SharedString {
        SharedString::from(&self.user_representation)
    }
}

impl ToEditor for SiteMetadata {
    fn to_editor(&self) -> SharedString {
        SharedString::from(&self.source_text())
    }
}

impl ToEditor for SiteUrl {
    fn to_editor(&self) -> SharedString {
        SharedString::from(&self.user_representation)
    }
}

impl ToEditor for StreamingQuality {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToEditor for String {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.as_str())
    }
}

impl ToEditor for Synopsis {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.content.as_str())
    }
}

impl ToEditor for TagAgenda {
    fn to_editor(&self) -> SharedString {
        // TODO: Figure out implementation
        SharedString::from("")
    }
}

impl ToEditor for ThemeFont {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToEditor for ThemeMode {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToEditor for ThemePaint {
    fn to_editor(&self) -> SharedString {
        let mut encoded = Vec::new();

        fn push(encoded: &mut Vec<String>, value_option: Option<impl ToString>) {
            match value_option {
                Some(value) => encoded.push(value.to_string()),
                None => encoded.push(String::new()),
            }
        }

        // IMPORTANT: The order must be kept in sync with how we decode this
        // in the corresponding FromEditorExtended trait implementation

        push(&mut encoded, self.accent_brightening);
        push(&mut encoded, self.accent_chroma);
        push(&mut encoded, self.accent_hue);
        push(&mut encoded, self.background_alpha);

        push(
            &mut encoded,
            self.background_image.as_ref().map(|image_reference| &image_reference.user_path)
        );

        push(&mut encoded, self.base_chroma);
        push(&mut encoded, self.base_hue);
        push(&mut encoded, self.dynamic_range);

        SharedString::from(&encoded.join("\n"))
    }
}

impl ToEditor for TrackNumbering {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToEditor for TrackOrder {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToEditor for u32 {
    fn to_editor(&self) -> SharedString {
        SharedString::from(&self.to_string())
    }
}

impl ToEditor for UrlSeed {
    fn to_editor(&self) -> SharedString {
        match self {
            UrlSeed::Fixed(seed) => SharedString::from(seed),
            UrlSeed::Random => SharedString::from("rotate")
        }
    }
}

impl ToEditor for Vec<DownloadLink> {
    // Serializes to interleaved label/url lines, e.g.:
    // "Foo\nhttps://example.com/foo\nBar\nhttps://example.com/bar"
    // (note that labels can be empty (lines) too)
    fn to_editor(&self) -> SharedString {
        self
            .iter()
            .map(|download_link| {
                let label = download_link.label.as_deref().unwrap_or("");
                let url = &download_link.url;

                format!("{label}\n{url}")
            })
            .collect::<Vec<_>>()
            .join("\n")
            .into()
    }
}

impl ToEditor for Vec<Link> {
    // Serializes to interleaved label/target lines, e.g.:
    // "Foo\nhttps://example.com/foo\nBar\nhttps://example.com/bar"
    // (note that labels can be empty (lines) too)
    fn to_editor(&self) -> SharedString {
        self
            .iter()
            .map(|link| {
                let label = link.label.as_deref().unwrap_or("");
                let target = &link.target;

                format!("{label}\n{target}")
            })
            .collect::<Vec<_>>()
            .join("\n")
            .into()
    }
}

impl ToEditor for Vec<PodcastCategory> {
    fn to_editor(&self) -> SharedString {
        self
            .iter()
            .map(|podcast_category| podcast_category.into())
            .collect::<Vec<String>>()
            .join("\n")
            .into()
    }
}

impl ToEditor for Vec<SiteAsset> {
    fn to_editor(&self) -> SharedString {
        self
            .iter()
            .map(|site_asset| site_asset.user_path.as_str())
            .collect::<Vec<_>>()
            .join("\n")
            .into()
    }
}

impl ToEditor for Vec<String> {
    fn to_editor(&self) -> SharedString {
        self.join("\n").into()
    }
}

impl ToEditor for Waveforms {
    fn to_editor(&self) -> SharedString {
        SharedString::from(self.key())
    }
}

impl ToEditor for YesBool {
    fn to_editor(&self) -> SharedString {
        match self {
            YesBool::No => SharedString::from("no"),
            YesBool::Yes => SharedString::from("yes")
        }
    }
}
