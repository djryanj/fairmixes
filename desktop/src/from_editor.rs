// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use chrono::{DateTime, NaiveDate, Utc};

use faircamp_core::{
    Cache,
    Context,
    CoverGenerator,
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
    SourcePath,
    StreamingQuality,
    Synopsis,
    ThemeFont,
    ThemeMode,
    ThemePaint,
    TrackNumbering,
    Waveforms,
    YesBool
};

/// Note that we expect the passed string to be valid for conversion, i.e. all
/// implementation of FromEditor assume that the provided value has been
/// (positively) validated already before passing.
pub trait FromEditor {
    fn from_editor(string: &str) -> Self;
}

pub trait FromEditorExtended {
    fn from_editor_extended(
        cache: &Mutex<Cache>,
        context: &Context,
        source_path: &SourcePath,
        string: &str
    ) -> Self;
}

impl FromEditor for CoverGenerator {
    fn from_editor(string: &str) -> CoverGenerator {
        CoverGenerator::try_from(string).unwrap()
    }
}

impl FromEditor for DateTime<Utc> {
    fn from_editor(string: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(string).unwrap().into()
    }
}

impl FromEditor for DownloadAccess {
    fn from_editor(string: &str) -> DownloadAccess {
        DownloadAccess::try_from(string).unwrap()
    }
}

impl FromEditor for DownloadCodes {
    fn from_editor(string: &str) -> DownloadCodes {
        DownloadCodes::from_multiline_unchecked(string)
    }
}

impl FromEditor for DownloadFormats {
    fn from_editor(string: &str) -> DownloadFormats {
        if string == "none" {
            DownloadFormats::None
        } else {
            string
                .split(',')
                .map(|format| DownloadFormat::try_from(format).unwrap())
                .collect::<Vec<_>>()
                .into()
        }
    }
}

impl FromEditor for EnabledBool {
    fn from_editor(string: &str) -> EnabledBool {
        match string {
            "disabled" => EnabledBool::Disabled,
            "enabled" => EnabledBool::Enabled,
            _ => unimplemented!()
        }
    }
}

impl FromEditor for ExternalUrl {
    fn from_editor(string: &str) -> ExternalUrl {
        ExternalUrl::try_from(string).unwrap()
    }
}

impl FromEditor for ExtraDownloads {
    fn from_editor(string: &str) -> ExtraDownloads {
        ExtraDownloads::try_from(string).unwrap()
    }
}

impl FromEditor for Feeds {
    fn from_editor(string: &str) -> Feeds {
        match string {
            "all" => Feeds::All,
            "disabled" => Feeds::Disabled,
            "media" => Feeds::Media,
            "podcast" => Feeds::Podcast,
            "textual" => Feeds::Textual,
            _ => {
                string
                    .split(',')
                    .map(|format| Feed::try_from(format).unwrap())
                    .collect::<Vec<_>>()
                    .into()
            }
        }
    }
}

impl FromEditor for FilesystemSafeString {
    fn from_editor(string: &str) -> FilesystemSafeString {
        FilesystemSafeString::try_from(string).unwrap()
    }
}

impl FromEditor for Flag {
    /// Somewhat of a special case: When we invoke this, we already validated
    /// the input value to be non-empty (which is all the information present
    /// in a flag), hence the output here is entirely independent of the
    /// passed parameter - it always produces a flag.
    fn from_editor(_string: &str) -> Flag {
        Flag
    }
}

impl FromEditor for ImageDescription {
    fn from_editor(string: &str) -> ImageDescription {
        ImageDescription::derive_type(string)
    }
}

impl FromEditor for MultilineString {
    fn from_editor(string: &str) -> MultilineString {
        MultilineString::new(string)
    }
}

impl FromEditor for NaiveDate {
    fn from_editor(string: &str) -> NaiveDate {
        NaiveDate::parse_from_str(string, "%Y-%m-%d").unwrap()
    }
}

impl FromEditor for Permalink {
    fn from_editor(string: &str) -> Permalink {
        Permalink::new_unchecked(string)
    }
}

impl FromEditor for PlatformIntegration {
    fn from_editor(string: &str) -> PlatformIntegration {
        PlatformIntegration::try_from(string).unwrap()
    }
}

impl FromEditor for Presentation {
    fn from_editor(string: &str) -> Presentation {
        Presentation::try_from(string).unwrap()
    }
}

impl FromEditor for Price {
    fn from_editor(string: &str) -> Price {
        Price::try_from(string).unwrap()
    }
}

impl FromEditor for SiteMetadata {
    fn from_editor(string: &str) -> SiteMetadata {
        SiteMetadata::parse(string).unwrap()
    }
}

impl FromEditor for SiteUrl {
    fn from_editor(string: &str) -> SiteUrl {
        SiteUrl::parse(string).unwrap()
    }
}

impl FromEditor for StreamingQuality {
    fn from_editor(string: &str) -> StreamingQuality {
        StreamingQuality::try_from(string).unwrap()
    }
}

impl FromEditor for String {
    fn from_editor(string: &str) -> String {
        String::from(string)
    }
}

impl FromEditor for Synopsis {
    fn from_editor(string: &str) -> Synopsis {
        Synopsis::try_from(string).unwrap()
    }
}

impl FromEditor for ThemeFont {
    fn from_editor(string: &str) -> ThemeFont {
        ThemeFont::try_from(string).unwrap()
    }
}

impl FromEditor for ThemeMode {
    fn from_editor(string: &str) -> ThemeMode {
        ThemeMode::try_from(string).unwrap()
    }
}

impl FromEditor for TrackNumbering {
    fn from_editor(string: &str) -> TrackNumbering {
        TrackNumbering::try_from(string).unwrap()
    }
}

impl FromEditor for ThemePaint {
    fn from_editor(string: &str) -> ThemePaint {
        // TODO: Implement
        todo!()
    }
}

impl FromEditor for u32 {
    fn from_editor(string: &str) -> u32 {
        string.parse().unwrap()
    }
}

impl FromEditor for Vec<DownloadLink> {
    fn from_editor(string: &str) -> Vec<DownloadLink> {
        let mut lines = string.lines().peekable();
        let mut download_links = Vec::new();

        while lines.peek().is_some() {
            let label = lines.next().unwrap().trim();
            let url = lines.next().unwrap().trim();

            let link = DownloadLink::new(label, url).unwrap();

            download_links.push(link);
        }

        download_links
    }
}

impl FromEditor for Vec<Link> {
    fn from_editor(string: &str) -> Vec<Link> {
        let mut lines = string.lines().peekable();
        let mut links = Vec::new();

        while lines.peek().is_some() {
            let label = lines.next().unwrap().trim();
            let target = lines.next().unwrap().trim();

            let link = Link::new(label, target).unwrap();

            links.push(link);
        }

        links
    }
}

impl FromEditor for Vec<PodcastCategory> {
    fn from_editor(string: &str) -> Vec<PodcastCategory> {
        string
            .lines()
            .filter_map(|line| {
                let line_trimmed = line.trim();

                if line_trimmed.is_empty() {
                    None
                } else {
                    Some(PodcastCategory::try_from(line_trimmed).unwrap())
                }
            })
            .collect::<Vec<_>>()
    }
}

impl FromEditor for Vec<String> {
    fn from_editor(string: &str) -> Vec<String> {
        string
            .lines()
            .filter_map(|line| {
                let line_trimmed = line.trim();

                if line_trimmed.is_empty() {
                    None
                } else {
                    Some(line_trimmed.to_string())
                }
            })
            .collect::<Vec<_>>()
    }
}

impl FromEditor for Waveforms {
    fn from_editor(string: &str) -> Waveforms {
        Waveforms::try_from(string).unwrap()
    }
}

impl FromEditorExtended for ImageReference {
    fn from_editor_extended(
        cache: &Mutex<Cache>,
        context: &Context,
        source_path: &SourcePath,
        string: &str
    ) -> ImageReference {
        let absolute_dir = context.site_dir.join(source_path.filesystem_relative());
        let absolute_path = Path::new(string);

        // We walk upwards from the (manifest) dir to find the first common
        // directory with the image path, and then we build the final user
        // path (which we write to the manifest) by concatenating the path
        // upwards we took (e.g. "../../") with the rest of the path that
        // leads to the image from there.
        for (distance, ancestor) in absolute_dir.ancestors().enumerate() {
            if let Ok(remainder) = absolute_path.strip_prefix(ancestor) {
                let user_path = Path::new(&"../".repeat(distance)).join(remainder);

                let source_path = absolute_path
                    .strip_prefix(&context.site_dir)
                    .unwrap()
                    .to_path_buf();

                let obtained_image = cache
                    .lock()
                    .unwrap()
                    .get_or_create_image_view(context, &source_path);

                let image_reference = ImageReference::new(
                    obtained_image,
                    user_path.display().to_string()
                );

                return image_reference;
            }
        }

        unreachable!();
    }
}

impl FromEditorExtended for Vec<SiteAsset> {
    fn from_editor_extended(
        cache: &Mutex<Cache>,
        context: &Context,
        source_path: &SourcePath,
        string: &str
    ) -> Vec<SiteAsset> {
        // Technically source_path is always the root path ("") here given
        // that the assets setting only exists on the site itself. We're
        // still implementing this in a generically applicable fashion.
        let absolute_dir = context.site_dir.join(source_path.filesystem_relative());

        string
            .lines()
            .filter_map(|line| {
                let line_trimmed = line.trim();

                if line_trimmed.is_empty() {
                    None
                } else {
                    let absolute_path = absolute_dir.join(line_trimmed);
                    let user_path = line_trimmed.to_string();

                    // TODO: This is actually fallible and at some point we
                    // should handle that too.
                    let site_asset = SiteAsset::new(absolute_path, user_path);

                    Some(site_asset)
                }
            })
            .collect::<Vec<_>>()
    }
}

impl FromEditor for YesBool {
    fn from_editor(string: &str) -> YesBool {
        match string {
            "no" => YesBool::No,
            "yes" => YesBool::Yes,
            _ => unimplemented!()
        }
    }
}
