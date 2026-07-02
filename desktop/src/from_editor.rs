// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{DateTime, NaiveDate, Utc};

use faircamp_core::{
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
    Link,
    MultilineString,
    Permalink,
    PlatformIntegration,
    PodcastCategory,
    Presentation,
    Price,
    Retag,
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

/// Note that we expect the passed string to be valid for conversion, i.e. all
/// implementation of FromEditor assume that the provided value has been
/// (positively) validated already before passing.
pub trait FromEditor: Sized {
    /// We use this to transform an encoded string coming from the editor into
    /// a typed value we can properly process and store in the site tree. If
    /// the encoded string indicates that we need to unset the value, we
    /// return None, otherwise Some(typed_value). Most often an empty string
    /// ("") indicates that the value needs to be unset, but exceptions
    /// exist. An encoded string can be e.g. be a date string, or a list of
    /// key/value pairs encoded as alternating lines, and so on.
    fn from_editor(string: &str) -> Option<Self>;
}
impl FromEditor for CoverGenerator {
    fn from_editor(string: &str) -> Option<CoverGenerator> {
        if string.is_empty() {
            None
        } else {
            Some(CoverGenerator::try_from(string).unwrap())
        }
    }
}

impl FromEditor for DateTime<Utc> {
    fn from_editor(string: &str) -> Option<DateTime<Utc>> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(DateTime::parse_from_rfc3339(trimmed).unwrap().into())
        }
    }
}

impl FromEditor for DownloadAccess {
    fn from_editor(string: &str) -> Option<DownloadAccess> {
        if string.is_empty() {
            None
        } else {
            Some(DownloadAccess::try_from(string).unwrap())
        }
    }
}

impl FromEditor for DownloadCodes {
    fn from_editor(string: &str) -> Option<DownloadCodes> {
        let download_codes = DownloadCodes::from_multiline_unchecked(string);

        if download_codes.is_empty() {
            None
        } else {
            Some(download_codes)
        }
    }
}

impl FromEditor for DownloadFormats {
    fn from_editor(string: &str) -> Option<DownloadFormats> {
        if string.is_empty() {
            None
        } else if string == "none" {
            Some(DownloadFormats::None)
        } else {
            let download_formats = string
                .split(',')
                .map(|format| DownloadFormat::try_from(format).unwrap())
                .collect::<Vec<_>>()
                .into();

            Some(download_formats)
        }
    }
}

impl FromEditor for EnabledBool {
    fn from_editor(string: &str) -> Option<EnabledBool> {
        match string {
            "" => None,
            "disabled" => Some(EnabledBool::Disabled),
            "enabled" => Some(EnabledBool::Enabled),
            _ => unimplemented!()
        }
    }
}

impl FromEditor for ExternalUrl {
    fn from_editor(string: &str) -> Option<ExternalUrl> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(ExternalUrl::try_from(trimmed).unwrap())
        }
    }
}

impl FromEditor for ExtraDownloads {
    fn from_editor(string: &str) -> Option<ExtraDownloads> {
        if string.is_empty() {
            None
        } else {
            Some(ExtraDownloads::try_from(string).unwrap())
        }
    }
}

impl FromEditor for Feeds {
    fn from_editor(string: &str) -> Option<Feeds> {
        match string {
            "" => None,
            "all" => Some(Feeds::All),
            "disabled" => Some(Feeds::Disabled),
            "media" => Some(Feeds::Media),
            "podcast" => Some(Feeds::Podcast),
            "textual" => Some(Feeds::Textual),
            _ => {
                let feeds = string
                    .split(',')
                    .map(|format| Feed::try_from(format).unwrap())
                    .collect::<Vec<_>>()
                    .into();

                Some(feeds)
            }
        }
    }
}

impl FromEditor for FilesystemSafeString {
    fn from_editor(string: &str) -> Option<FilesystemSafeString> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(FilesystemSafeString::try_from(trimmed).unwrap())
        }
    }
}

impl FromEditor for Flag {
    fn from_editor(string: &str) -> Option<Flag> {
        if string.is_empty() {
            None
        } else {
            Some(Flag)
        }
    }
}

impl FromEditor for ImageDescription {
    fn from_editor(string: &str) -> Option<ImageDescription> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(ImageDescription::derive_type(trimmed))
        }
    }
}

impl FromEditor for MultilineString {
    fn from_editor(string: &str) -> Option<MultilineString> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(MultilineString::new(trimmed))
        }
    }
}

impl FromEditor for NaiveDate {
    fn from_editor(string: &str) -> Option<NaiveDate> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").unwrap())
        }
    }
}

impl FromEditor for Permalink {
    fn from_editor(string: &str) -> Option<Permalink> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(Permalink::new_unchecked(trimmed))
        }
    }
}

impl FromEditor for PlatformIntegration {
    fn from_editor(string: &str) -> Option<PlatformIntegration> {
        if string.is_empty() {
            None
        } else {
            Some(PlatformIntegration::try_from(string).unwrap())
        }
    }
}

impl FromEditor for Presentation {
    fn from_editor(string: &str) -> Option<Presentation> {
        if string.is_empty() {
            None
        } else {
            Some(Presentation::try_from(string).unwrap())
        }
    }
}

impl FromEditor for Price {
    fn from_editor(string: &str) -> Option<Price> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(Price::try_from(trimmed).unwrap())
        }
    }
}

impl FromEditor for Retag {
    fn from_editor(string: &str) -> Option<Retag> {
        if string.is_empty() {
            None
        } else {
            Some(Retag::try_from(string).unwrap())
        }
    }
}

impl FromEditor for SiteMetadata {
    fn from_editor(string: &str) -> Option<SiteMetadata> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(SiteMetadata::parse(trimmed).unwrap())
        }
    }
}

impl FromEditor for SiteUrl {
    fn from_editor(string: &str) -> Option<SiteUrl> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(SiteUrl::parse(trimmed).unwrap())
        }
    }
}

impl FromEditor for StreamingQuality {
    fn from_editor(string: &str) -> Option<StreamingQuality> {
        if string.is_empty() {
            None
        } else {
            Some(StreamingQuality::try_from(string).unwrap())
        }
    }
}

impl FromEditor for String {
    fn from_editor(string: &str) -> Option<String> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(String::from(trimmed))
        }
    }
}

impl FromEditor for Synopsis {
    fn from_editor(string: &str) -> Option<Synopsis> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(Synopsis::try_from(trimmed).unwrap())
        }
    }
}

impl FromEditor for TagMode {
    fn from_editor(string: &str) -> Option<TagMode> {
        if string.is_empty() {
            None
        } else {
            Some(TagMode::try_from(string).unwrap())
        }
    }
}

impl FromEditor for ThemeFont {
    fn from_editor(string: &str) -> Option<ThemeFont> {
        if string.is_empty() {
            None
        } else {
            Some(ThemeFont::try_from(string).unwrap())
        }
    }
}

impl FromEditor for ThemeMode {
    fn from_editor(string: &str) -> Option<ThemeMode> {
        if string.is_empty() {
            None
        } else {
            Some(ThemeMode::try_from(string).unwrap())
        }
    }
}

impl FromEditor for TrackNumbering {
    fn from_editor(string: &str) -> Option<TrackNumbering> {
        if string.is_empty() {
            None
        } else {
            Some(TrackNumbering::try_from(string).unwrap())
        }
    }
}

impl FromEditor for TrackOrder {
    fn from_editor(string: &str) -> Option<TrackOrder> {
        if string.is_empty() {
            None
        } else {
            Some(TrackOrder::try_from(string).unwrap())
        }
    }
}

impl FromEditor for u32 {
    fn from_editor(string: &str) -> Option<u32> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.parse().unwrap())
        }
    }
}

impl FromEditor for UrlSeed {
    fn from_editor(string: &str) -> Option<UrlSeed> {
        let trimmed = string.trim();

        if trimmed.is_empty() {
            None
        } else {
            Some(UrlSeed::from(trimmed))
        }
    }
}

impl FromEditor for Vec<DownloadLink> {
    fn from_editor(string: &str) -> Option<Vec<DownloadLink>> {
        if string.is_empty() {
            None
        } else {
            let mut split_iter = string.split('\n').peekable();
            let mut links = Vec::new();

            while split_iter.peek().is_some() {
                let label = split_iter.next().unwrap().trim();
                let url = split_iter.next().unwrap().trim();

                if url.is_empty() {
                    continue;
                }

                let link = if label.is_empty() {
                    DownloadLink::with_url(url)
                } else {
                    DownloadLink::with_label(label, url)
                };

                links.push(link);
            }

            Some(links)
        }
    }
}

impl FromEditor for Vec<Link> {
    fn from_editor(string: &str) -> Option<Vec<Link>> {
        if string.is_empty() {
            None
        } else {
            let mut split_iter = string.split('\n').peekable();
            let mut links = Vec::new();

            while split_iter.peek().is_some() {
                let label = split_iter.next().unwrap().trim();
                let target = split_iter.next().unwrap().trim();

                if target.is_empty() {
                    continue;
                }

                let link = if label.is_empty() {
                    if target.starts_with('#') {
                        Link::anchor(target)
                    } else {
                        Link::url(target)
                    }
                } else {
                    if target.starts_with('#') {
                        Link::labelled_anchor(target, label)
                    } else {
                        Link::labelled_url(label, target)
                    }
                };

                links.push(link);
            }

            Some(links)
        }
    }
}

impl FromEditor for Vec<PodcastCategory> {
    fn from_editor(string: &str) -> Option<Vec<PodcastCategory>> {
        let podcast_categories = string
            .lines()
            .filter_map(|line| {
                let line_trimmed = line.trim();

                if line_trimmed.is_empty() {
                    None
                } else {
                    Some(PodcastCategory::try_from(line_trimmed).unwrap())
                }
            })
            .collect::<Vec<_>>();

        if podcast_categories.is_empty() {
            None
        } else {
            Some(podcast_categories)
        }
    }
}

impl FromEditor for Vec<String> {
    fn from_editor(string: &str) -> Option<Vec<String>> {
        let strings = string
            .lines()
            .filter_map(|line| {
                let line_trimmed = line.trim();

                if line_trimmed.is_empty() {
                    None
                } else {
                    Some(line_trimmed.to_string())
                }
            })
            .collect::<Vec<_>>();

        if strings.is_empty() {
            None
        } else {
            Some(strings)
        }
    }
}

impl FromEditor for Visibility {
    fn from_editor(string: &str) -> Option<Visibility> {
        if string.is_empty() {
            None
        } else {
            Some(Visibility::try_from(string).unwrap())
        }
    }
}

impl FromEditor for Waveforms {
    fn from_editor(string: &str) -> Option<Waveforms> {
        if string.is_empty() {
            None
        } else {
            Some(Waveforms::try_from(string).unwrap())
        }
    }
}

impl FromEditor for YesBool {
    fn from_editor(string: &str) -> Option<YesBool> {
        match string {
            "" => None,
            "no" => Some(YesBool::No),
            "yes" => Some(YesBool::Yes),
            _ => unimplemented!()
        }
    }
}
