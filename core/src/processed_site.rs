// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Ordering;
use std::ops::{Range, RangeInclusive};
use std::path::PathBuf;

use chrono::NaiveDate;
use indoc::formatdoc;
use serde::{Deserialize, Serialize};

use faircamp_util::url_safe_hash_base64;

use crate::{
    ArtistAsset,
    ArtistAssets,
    Asset,
    Audio,
    AudioFormat,
    AudioFormatFamily,
    Context,
    CoverAsset,
    CoverAssets,
    DownloadAccessBundle,
    Extra,
    ExtraDownloads,
    Feed,
    FeedImageAsset,
    Feeds,
    HtmlAndStripped,
    Link,
    Multitrack,
    PlatformIntegration,
    PodcastCategory,
    Presentation,
    ProceduralCoverAsset,
    ProceduralCoverMutable,
    SiteAsset,
    SiteMetadata,
    SiteMetadataToken,
    SiteUrl,
    SortDirection,
    ThemeBase,
    ThemeFont,
    ThemeVarsHsl,
    ThemeVarsOklch,
    TrackNumber,
    Waveforms
};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcArchive {
    /// In almost all cases this holds only a single format, in which all
    /// tracks contained in the archive are encoded. The only case where this
    /// might contain more formats is when the archive is generated with the
    /// `Original` audio format and that source audio formats happen to be
    /// different across the tracks of the release.
    pub formats: Vec<ProcAudioFormat>,
    pub key: String,
    pub path: PathBuf,
    pub size: u64
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcArtist {
    pub aliases: Vec<String>,
    pub copy_link: bool,
    pub external_page: Option<String>,
    pub feed_image: Option<ProcFeedImage>,
    pub feeds: ProcFeeds,
    pub homepage: bool,
    pub image: Option<ProcArtistImage>,
    pub links: Vec<Link>,
    pub local_page: bool,
    pub m3u: bool,
    pub more: Option<HtmlAndStripped>,
    pub more_label: Option<String>,
    pub name: String,
    pub permalink: String,
    pub platform_integration: PlatformIntegration,
    pub podcast: ProcPodcastMeta,
    pub searchable: bool,
    pub synopsis: Option<String>,
    pub theme: ProcTheme,
    pub unlisted: bool
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcArtistImage {
    pub content_hash: String,
    pub description: Option<String>,
    pub fixed_max_320: ProcArtistImageAsset,
    pub fixed_max_480: Option<ProcArtistImageAsset>,
    pub fixed_max_640: Option<ProcArtistImageAsset>,
    pub fluid_max_640: ProcArtistImageAsset,
    pub fluid_max_960: Option<ProcArtistImageAsset>,
    pub fluid_max_1280: Option<ProcArtistImageAsset>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcArtistImageAsset {
    pub path: PathBuf,
    pub format: String,
    pub height: u32,
    pub size: u64,
    pub width: u32
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcAudio {
    pub assets: Vec<ProcAudioAsset>,
    pub duration: f32,
    pub peaks: Vec<u8>
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcAudioAsset {
    pub download: bool,
    pub format: ProcAudioFormat,
    pub key: String,
    pub path: PathBuf,
    pub size: u64,
    pub stream: bool
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub enum ProcAudioFormat {
    Aac,
    Aiff,
    Alac,
    Flac,
    Mp3 {
        bitrate: Option<RangeInclusive<u16>>
    },
    OggVorbis,
    Opus {
        bitrate: Option<RangeInclusive<u16>>
    },
    Wav
}

// TODO: We might want to add image dimension metadata for renderers that want
// to use it?
#[derive(Clone, Debug, Deserialize, Hash, Serialize)]
pub struct ProcBackgroundAsset {
    pub content_hash: String,
    pub path: PathBuf,
    pub size: u64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProcCatalog {
    pub copy_link: bool,
    pub feed_image: Option<ProcFeedImage>,
    pub feeds: ProcFeeds,
    pub image: Option<ProcArtistImage>,
    pub links: Vec<Link>,
    pub local_page: bool,
    pub m3u: bool,
    pub more: Option<HtmlAndStripped>,
    pub more_label: Option<String>,
    pub permalink: String,
    pub platform_integration: PlatformIntegration,
    pub podcast: ProcPodcastMeta,
    pub synopsis: Option<String>,
    pub theme: ProcTheme,
    pub title: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcCoverAsset {
    pub path: PathBuf,
    pub edge_size: u32,
    pub size: u64
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcCover {
    pub content_hash: String,
    pub description: Option<String>,
    pub max_160: ProcCoverAsset,
    pub max_320: Option<ProcCoverAsset>,
    pub max_480: Option<ProcCoverAsset>,
    pub max_800: Option<ProcCoverAsset>,
    pub max_1280: Option<ProcCoverAsset>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcExtra {
    pub path: PathBuf,
    pub sanitized_filename: String,
    pub size: u64
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcFeedImage {
    pub content_hash: String,
    pub description: Option<String>,
    pub edge_size: u32,
    pub path: PathBuf,
    pub size: u64
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcFeeds {
    pub atom: bool,
    pub media_rss: bool,
    pub plain_rss: bool,
    pub podcast_rss: bool
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcMultitrack {
    pub archives: Vec<ProcArchive>,
    pub asset_basename: String,
    pub copy_link: bool,
    pub cover: Option<ProcCover>,
    pub download_access: DownloadAccessBundle,
    pub embedding: bool,
    pub extra_downloads: ExtraDownloads,
    /// Additional files that are included in the download archive,
    /// such as additional images, liner notes, etc.
    pub extras: Vec<ProcExtra>,
    pub extras_label: Option<String>,
    pub feed_image: Option<ProcFeedImage>,
    pub feeds: ProcFeeds,
    pub homepage: bool,
    pub links: Vec<Link>,
    pub local_page: bool,
    pub m3u: bool,
    pub main_artists: Vec<String>,
    pub more: Option<HtmlAndStripped>,
    pub more_label: Option<String>,
    pub offline: bool,
    pub permalink: String,
    pub platform_integration: PlatformIntegration,
    pub podcast: ProcPodcastMeta,
    pub presentation: Presentation,
    pub release_date: Option<NaiveDate>,
    pub speed_controls: bool,
    pub support_artists: Vec<String>,
    pub synopsis: Option<String>,
    pub theme: ProcTheme,
    pub title: String,
    pub tracks: Vec<ProcTrack>,
    pub unlisted: bool
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcPodcastMeta {
    pub categories: Vec<PodcastCategory>,
    pub explicit: bool
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum ProcRelease {
    Multitrack(ProcMultitrack),
    Track(ProcTrack)
}

#[derive(Clone)]
pub enum ProcReleaseRef<'a> {
    Multitrack(&'a ProcMultitrack),
    Track(&'a ProcTrack)
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProcSite {
    pub artists: Vec<ProcArtist>,
    /// Regardless of how the user supplied it, we are storing the base_url in
    /// a normalized form that ensures a trailing slash is always present
    /// (https://example.com/).
    pub base_url: Option<SiteUrl>,
    pub catalogs: Vec<ProcCatalog>,
    pub clean_urls: bool,
    pub faircamp_signature: bool,
    pub favicon: bool,
    pub feature_support_artists: bool,
    pub label_mode: bool,
    pub language_code: String,
    pub links: Vec<Link>,
    pub releases: Vec<ProcRelease>,
    pub show_support_artists: bool,
    pub site_assets: Vec<ProcSiteAsset>,
    pub site_metadata: Option<ProcSiteMetadata>,
    pub title: String,
    /// Most asset urls contain a deterministically random (=hashed) path
    /// segment. Out of the box, a static default string is used as a salt
    /// for hashing, which means that initially all urls remain stable
    /// between deployments. Faircamp's configuration allows to either
    /// override the salt manually (thereby keeping urls valid until a
    /// different salt is set), or let it be automatically randomized on each
    /// deployment, thereby invalidating all download asset urls on each
    /// deployment.
    pub url_salt: String
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProcSiteAsset {
    pub content_hash: String,
    pub filename: String,
    pub path: PathBuf
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProcSiteMetadata {
    pub tokens: Vec<ProcSiteMetadataToken>
}

#[derive(Debug, Deserialize, Serialize)]
pub enum ProcSiteMetadataToken {
    Markup(String),
    SiteAsset {
        filename: String,
        hash: String
    }
}

#[derive(Clone, Debug, Deserialize, Hash, Serialize)]
pub struct ProcTheme {
    pub dark: Option<ProcThemePaint>,
    pub font: ThemeFont,
    pub light: Option<ProcThemePaint>,
    pub round_corners: bool,
    pub waveforms: Waveforms
}

#[derive(Clone, Debug, Deserialize, Hash, Serialize)]
pub struct ProcThemePaint {
    pub accent_brightening: u8,
    pub accent_chroma: u8,
    pub accent_hue: u16,
    pub background_alpha: u8,
    pub background_image: Option<ProcBackgroundAsset>,
    pub base_chroma: u8,
    pub base_hue: u16,
    pub dynamic_range: u8
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcTrack {
    pub artists: Vec<String>,
    pub asset_basename: String,
    pub audio: Option<ProcAudio>,
    pub copy_link: bool,
    pub cover: Option<ProcCover>,
    pub download_access: DownloadAccessBundle,
    pub embedding: bool,
    pub extra_downloads: ExtraDownloads,
    pub extras: Vec<ProcExtra>,
    pub extras_label: Option<String>,
    pub homepage: bool,
    pub links: Vec<Link>,
    pub local_page: bool,
    pub more: Option<HtmlAndStripped>,
    pub more_label: Option<String>,
    pub number: TrackNumber,
    pub number_formatted: String,
    pub permalink: String,
    pub platform_integration: PlatformIntegration,
    pub podcast_explicit: bool,
    pub release_date: Option<NaiveDate>,
    pub speed_controls: bool,
    pub synopsis: Option<String>,
    pub theme: ProcTheme,
    pub title: String,
    pub unlisted: bool
}

/// When we return a "flattened" track listing for an artist or for a catalog,
/// we sometimes need to know/access the multitrack for those tracks that were
/// taken from a multitrack, and this utility struct is used for it.
pub struct ProcTrackWithMultitrackContext<'a> {
    pub multitrack: Option<&'a ProcMultitrack>,
    pub track: &'a ProcTrack
}

impl ProcArchive {
    // TODO: It would be great if this could factor in bitrate for ranking
    // (in a way comparable across different formats!)
    pub fn cmp_download_rank(
        a: &ProcArchive,
        b: &ProcArchive,
        direction: SortDirection
    ) -> Ordering {
        // First we sort archives with fewer formats to the top (why: someone
        // who downloads a release would probably prefer all tracks to be in
        // the same format).
        let ordering = a.formats.len().cmp(&b.formats.len())
            .then_with(|| {
                // As second criteria (if both archives have the same amount
                // of formats, which in practice will almost always be
                // exactly one format) we take the sum of all download ranks
                // of all formats (again, usually only one) and sort the one
                // with the higher download rank (= lower number) to the
                // top.
                let a_summed_download_rank: u8 = a.formats
                    .iter()
                    .map(|format| format.download_rank())
                    .sum();

                let b_summed_download_rank: u8 = b.formats
                    .iter()
                    .map(|format| format.download_rank())
                    .sum();

                a_summed_download_rank.cmp(&b_summed_download_rank)
            });

        direction.orient(ordering)
    }

    pub fn from(
        asset: &Asset,
        audio_format: AudioFormat,
        context: &Context,
        multitrack: &Multitrack
    ) -> ProcArchive {
        let mut formats: Vec<ProcAudioFormat> = Vec::new();

        for track in multitrack.tracks_ref() {
            if let Some(audio_view) = &track.audio_view {
                let proc_audio_format = ProcAudioFormat::from(&audio_view, audio_format);

                if !formats
                    .iter_mut()
                    .any(|format| format.merge(&proc_audio_format))
                {
                    formats.push(proc_audio_format);
                }
            }
        }

        let key = audio_format.key().to_string();
        let path = context.cache_dir.join(&asset.filename);
        let size = asset.filesize_bytes;

        ProcArchive {
            formats,
            path,
            key,
            size
        }
    }

    /// Maps a Vec of download formats to a tuple ...
    /// - .0 => the original format
    /// - .1 => boolean saying whether the format is recommended
    pub fn with_recommendation<'a>(
        archives: &[&'a ProcArchive]
    ) -> Vec<(&'a ProcArchive, bool)> {
        let mut recommendation_given = false;

        archives
            .iter()
            .map(|archive| {
                if !recommendation_given &&
                    archive.formats.iter().all(|format| format.recommended_download())
                {
                    recommendation_given = true;
                    (*archive, true)
                } else {
                    (*archive, false)
                }
            })
            .collect()
    }
}

impl ProcArtistImage {
    pub fn all_assets(&self) -> Vec<&ProcArtistImageAsset> {
        let mut result = Vec::with_capacity(4);

        result.push(&self.fixed_max_320);
        if let Some(asset) = &self.fixed_max_480 { result.push(asset); }
        if let Some(asset) = &self.fixed_max_640 { result.push(asset); }
        result.push(&self.fluid_max_640);
        if let Some(asset) = &self.fluid_max_960 { result.push(asset); }
        if let Some(asset) = &self.fluid_max_1280 { result.push(asset); }

        result
    }

    pub fn from(
        artist_assets: &ArtistAssets,
        content_hash: String,
        context: &Context,
        description: Option<String>
    ) -> ProcArtistImage {
            let fixed_max_320 = ProcArtistImageAsset::from(&artist_assets.fixed_max_320, context);
            let fluid_max_640 = ProcArtistImageAsset::from(&artist_assets.fluid_max_640, context);

            let fixed_max_480 = artist_assets.fixed_max_480
                .as_ref()
                .map(|artist_asset| ProcArtistImageAsset::from(artist_asset, context));

            let fixed_max_640 = artist_assets.fixed_max_640
                .as_ref()
                .map(|artist_asset| ProcArtistImageAsset::from(artist_asset, context));

            let fluid_max_960 = artist_assets.fluid_max_960
                .as_ref()
                .map(|artist_asset| ProcArtistImageAsset::from(artist_asset, context));

            let fluid_max_1280 = artist_assets.fluid_max_1280
                .as_ref()
                .map(|artist_asset| ProcArtistImageAsset::from(artist_asset, context));


        ProcArtistImage {
            content_hash,
            fixed_max_320,
            fixed_max_480,
            fixed_max_640,
            fluid_max_640,
            fluid_max_960,
            fluid_max_1280,
            description
        }
    }
}

impl ProcArtistImageAsset {
    pub fn from(
        artist_asset: &ArtistAsset,
        context: &Context
    ) -> ProcArtistImageAsset {
        ProcArtistImageAsset {
            path: context.cache_dir.join(&artist_asset.filename),
            format: artist_asset.format.clone(),
            height: artist_asset.height,
            size: artist_asset.filesize_bytes,
            width: artist_asset.width
        }
    }
}

impl ProcAudioAsset {
    pub fn extension(&self) -> &str {
        self.path
            .extension()
            .unwrap()
            .to_str()
            .unwrap()
    }

    /// Maps a Vec of download formats to a tuple ...
    /// - .0 => the original format
    /// - .1 => boolean saying whether the format is recommended
    pub fn with_recommendation(
        audio_assets: &[ProcAudioAsset]
    ) -> Vec<(&ProcAudioAsset, bool)> {
        let mut recommendation_given = false;

        audio_assets
            .iter()
            .map(|audio_asset| {
                if !recommendation_given && audio_asset.format.recommended_download() {
                    recommendation_given = true;
                    (audio_asset, true)
                } else {
                    (audio_asset, false)
                }
            })
            .collect()
    }
}

impl ProcAudioFormat {
    pub fn cmp_download_rank(
        a: &ProcAudioFormat,
        b: &ProcAudioFormat,
        direction: SortDirection
    ) -> Ordering {
        let ordering = a.download_rank().cmp(&b.download_rank());
        direction.orient(ordering)
    }

    // TODO: Implement this as cmp(a, b) function that also compares the
    // bitrate ranges when the format is the same
    pub fn download_rank(&self) -> u8 {
        match self {
            ProcAudioFormat::Opus { .. } => 1,
            ProcAudioFormat::Mp3 { .. } => 2,
            ProcAudioFormat::OggVorbis => 3,
            ProcAudioFormat::Flac => 4,
            ProcAudioFormat::Alac => 5,
            ProcAudioFormat::Aac => 5,
            ProcAudioFormat::Wav => 6,
            ProcAudioFormat::Aiff => 7
        }
    }

    pub fn family(&self) -> AudioFormatFamily {
        match self {
            ProcAudioFormat::Aac => AudioFormatFamily::Aac,
            ProcAudioFormat::Aiff => AudioFormatFamily::Aiff,
            ProcAudioFormat::Alac => AudioFormatFamily::Alac,
            ProcAudioFormat::Flac => AudioFormatFamily::Flac,
            ProcAudioFormat::Mp3 { .. } => AudioFormatFamily::Mp3,
            ProcAudioFormat::OggVorbis => AudioFormatFamily::OggVorbis,
            ProcAudioFormat::Opus { .. } => AudioFormatFamily::Opus,
            ProcAudioFormat::Wav => AudioFormatFamily::Wav
        }
    }

    pub fn from(
        audio: &Audio,
        audio_format: AudioFormat
    ) -> ProcAudioFormat {
        match audio_format {
            AudioFormat::Aac => ProcAudioFormat::Aac,
            AudioFormat::Aiff => ProcAudioFormat::Aiff,
            AudioFormat::Alac => ProcAudioFormat::Alac,
            AudioFormat::Flac => ProcAudioFormat::Flac,
            AudioFormat::Mp3VbrV0 => {
                // V0 equals VBR 220-260 KB/s
                // (see https://trac.ffmpeg.org/wiki/Encode/MP3)
                ProcAudioFormat::Mp3 {
                    bitrate: Some(220..=260)
                }
            }
            AudioFormat::Mp3VbrV5 => {
                // V5 equals VBR 120-150 KB/s
                // (see https://trac.ffmpeg.org/wiki/Encode/MP3)
                ProcAudioFormat::Mp3 {
                    bitrate: Some(120..=150)
                }
            }
            AudioFormat::Mp3VbrV7 => {
                // V7 equals VBR 80-120 KB/s
                // (see https://trac.ffmpeg.org/wiki/Encode/MP3)
                ProcAudioFormat::Mp3 {
                    bitrate: Some(80..=120)
                }
            }
            AudioFormat::OggVorbis => ProcAudioFormat::OggVorbis,
            AudioFormat::Opus48Kbps => {
                ProcAudioFormat::Opus {
                    bitrate: Some(48..=48)
                }
            }
            AudioFormat::Opus96Kbps => {
                ProcAudioFormat::Opus {
                    bitrate: Some(96..=96)
                }
            }
            AudioFormat::Opus128Kbps => {
                ProcAudioFormat::Opus {
                    bitrate: Some(128..=128)
                }
            }
            AudioFormat::Original => {
                // For user-supplied original formats we do a rough mapping
                // based on the audio format only (until we implement more
                // fine-grained inspection during decoding).
                match audio.format_family {
                    AudioFormatFamily::Aac => ProcAudioFormat::Aac,
                    AudioFormatFamily::Aiff => ProcAudioFormat::Aiff,
                    AudioFormatFamily::Alac => ProcAudioFormat::Alac,
                    AudioFormatFamily::Flac => ProcAudioFormat::Flac,
                    AudioFormatFamily::Mp3 => ProcAudioFormat::Mp3 { bitrate: None },
                    AudioFormatFamily::OggVorbis => ProcAudioFormat::OggVorbis,
                    AudioFormatFamily::Opus => ProcAudioFormat::Opus { bitrate: None },
                    AudioFormatFamily::Wav => ProcAudioFormat::Wav
                }
            }
            AudioFormat::Wav => ProcAudioFormat::Wav
        }
    }

    /// Two formats can be merged when they are the same format family. If the
    /// bitrate ranges diverge between the two, the range of the format being
    /// merged into is expanded to cover both ranges.
    pub fn merge(
        &mut self,
        other: &ProcAudioFormat
    ) -> bool {
        match (self, other) {
            (ProcAudioFormat::Aac, ProcAudioFormat::Aac) => true,
            (ProcAudioFormat::Aiff, ProcAudioFormat::Aiff) => true,
            (ProcAudioFormat::Alac, ProcAudioFormat::Alac) => true,
            (ProcAudioFormat::Flac, ProcAudioFormat::Flac) => true,
            (
                ProcAudioFormat::Mp3 { bitrate },
                ProcAudioFormat::Mp3 { bitrate: other_bitrate }
            ) => {
                if let (Some(bitrate), Some(other_bitrate)) = (bitrate.as_mut(), other_bitrate) {
                    let merged_lowest_bitrate = *bitrate.start().min(other_bitrate.start());
                    let merged_highest_bitrate = *bitrate.end().max(other_bitrate.end());

                    *bitrate = merged_lowest_bitrate..=merged_highest_bitrate;
                } else {
                    *bitrate = None;
                }

                true
            }
            (ProcAudioFormat::OggVorbis, ProcAudioFormat::OggVorbis) => true,
            (
                ProcAudioFormat::Opus { bitrate },
                ProcAudioFormat::Opus { bitrate: other_bitrate }
            ) => {
                if let (Some(bitrate), Some(other_bitrate)) = (bitrate.as_mut(), other_bitrate) {
                    let merged_lowest_bitrate = *bitrate.start().min(other_bitrate.start());
                    let merged_highest_bitrate = *bitrate.end().max(other_bitrate.end());

                    *bitrate = merged_lowest_bitrate..=merged_highest_bitrate;
                } else {
                    *bitrate = None;
                }

                true
            }
            (ProcAudioFormat::Wav, ProcAudioFormat::Wav) => true,
            _ => false
        }
    }

    pub fn recommended_download(&self) -> bool {
        match self {
            ProcAudioFormat::Aac |   // non-free technology
            ProcAudioFormat::Aiff |  // wasteful
            ProcAudioFormat::Wav     // wasteful
                => false,
            ProcAudioFormat::Alac |
            ProcAudioFormat::Flac |
            ProcAudioFormat::Mp3 { .. } |
            ProcAudioFormat::OggVorbis |
            ProcAudioFormat::Opus { .. }
                => true
        }
    }

    /// The mime type that is used for the <source> tag in the streaming player.
    ///
    /// References for opus:
    /// https://datatracker.ietf.org/doc/html/rfc7845#section-9
    /// https://developer.mozilla.org/en-US/docs/Web/HTML/Element/audio#audio_with_multiple_source_elements
    pub fn source_type(&self) -> &str {
        match self {
            ProcAudioFormat::Aac => "audio/aac",
            ProcAudioFormat::Aiff => "audio/aiff",
            ProcAudioFormat::Alac => "audio/mp4",
            ProcAudioFormat::Flac => "audio/flac",
            ProcAudioFormat::Mp3 { .. } => "audio/mpeg",
            ProcAudioFormat::OggVorbis => "audio/ogg",
            ProcAudioFormat::Opus { .. } => "audio/ogg; codecs=opus",
            ProcAudioFormat::Wav => "audio/wav"
        }
    }

    /// A more verbose, user-facing description (e.g. for a download button)
    pub fn user_label(&self) -> String {
        match self {
            ProcAudioFormat::Aac => String::from("AAC"),
            ProcAudioFormat::Aiff => String::from("AIFF"),
            ProcAudioFormat::Alac => String::from("ALAC"),
            ProcAudioFormat::Flac => String::from("FLAC"),
            ProcAudioFormat::Mp3 { bitrate } => {
                match bitrate {
                    Some(range) => {
                        let lowest_bitrate = range.start();
                        let highest_bitrate = range.end();

                        if lowest_bitrate == highest_bitrate {
                            format!("MP3 {lowest_bitrate}Kbps")
                        } else {
                            format!("MP3 {lowest_bitrate}-{highest_bitrate}Kbps")
                        }
                    }
                    None => String::from("MP3")
                }
            }
            ProcAudioFormat::OggVorbis => String::from("Ogg Vorbis"),
            ProcAudioFormat::Opus { bitrate } => {
                match bitrate {
                    Some(range) => {
                        let lowest_bitrate = range.start();
                        let highest_bitrate = range.end();

                        if lowest_bitrate == highest_bitrate {
                            format!("Opus {lowest_bitrate}Kbps")
                        } else {
                            format!("Opus {lowest_bitrate}-{highest_bitrate}Kbps")
                        }
                    }
                    None => String::from("Opus")
                }
            }
            ProcAudioFormat::Wav => String::from("WAV")
        }
    }

    /// Maps a Vec of download formats to a tuple ...
    /// - .0 => the original format
    /// - .1 => boolean saying whether the format is recommended
    pub fn with_recommendation<'a>(
        formats: &[&'a ProcAudioFormat]
    ) -> Vec<(&'a ProcAudioFormat, bool)> {
        let mut recommendation_given = false;

        formats
            .into_iter()
            .map(|format| {
                if !recommendation_given && format.recommended_download() {
                    recommendation_given = true;
                    (*format, true)
                } else {
                    (*format, false)
                }
            })
            .collect()
    }
}

impl ProcFeeds {
    /// Whether any type of feed is enabled
    pub fn any_requested(&self) -> bool {
        self.atom ||
        self.media_rss ||
        self.plain_rss ||
        self.podcast_rss
    }

    /// Whether any type of RSS feed (Media RSS, Plain RSS or Podcast RSS)
    /// was requested
    pub fn any_rss_requested(&self) -> bool {
        self.media_rss ||
        self.plain_rss ||
        self.podcast_rss
    }
}

impl From<Feeds> for ProcFeeds {
    fn from(feeds: Feeds) -> ProcFeeds {
        let mut atom = false;
        let mut media_rss = false;
        let mut plain_rss = false;
        let mut podcast_rss = false;

        match feeds {
            Feeds::All => {
                atom = true;
                media_rss = true;
                plain_rss = true;
                podcast_rss = true;
            }
            Feeds::Custom(feeds) => {
                for feed in feeds {
                    match feed {
                        Feed::Atom => atom = true,
                        Feed::MediaRSS => media_rss = true,
                        Feed::PlainRSS => plain_rss = true,
                        Feed::PodcastRSS => podcast_rss = true
                    }
                }
            }
            Feeds::Disabled => { }
            Feeds::Media => {
                media_rss = true;
                podcast_rss = true;
            }
            Feeds::Podcast => {
                podcast_rss = true;
            }
            Feeds::Textual => {
                atom = true;
                plain_rss = true;
            }
        }

        ProcFeeds {
            atom,
            media_rss,
            plain_rss,
            podcast_rss
        }
    }
}

impl ProcSite {
    pub fn adaptive_theme_requested(&self) -> bool {
        self.artists.iter().any(|artist| {
            artist.theme.dark.is_some() && artist.theme.light.is_some()
        }) ||
        self.catalogs.iter().any(|catalog| {
            catalog.theme.dark.is_some() && catalog.theme.light.is_some()
        }) ||
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => {
                        multitrack.theme.dark.is_some() &&
                        multitrack.theme.light.is_some()
                    }
                    ProcRelease::Track(track) => {
                        track.theme.dark.is_some() &&
                        track.theme.light.is_some()
                    }
                }
            })
    }

    /// By using this we signal that in the respective location in the code we
    /// expect base_url to be present (because we made sure of it). Panics if
    /// base_url is not available.
    pub fn base_url_unchecked(&self) -> &SiteUrl {
        self.base_url.as_ref().unwrap()
    }

    /// Whether at least one embed was requested to be generated somewhere.
    /// This lets us know to generate some css/js used in embeds only, and/or
    /// to print a warning in case the base_url is missing and we hence
    /// couldn't generate any embeds in spite of them being requested.
    pub fn embeds_requested(&self) -> bool {
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => {
                        multitrack.embedding ||
                        multitrack.tracks.iter().any(|track| track.embedding)
                    }
                    ProcRelease::Track(track) => {
                        track.embedding
                    }
                }
            })
    }

    pub fn feeds_requested(&self) -> bool {
        self.artists.iter().any(|artist| artist.feeds.any_requested()) ||
        self.catalogs.iter().any(|catalog| catalog.feeds.any_requested()) ||
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => {
                        multitrack.feeds.any_requested()
                    }
                    ProcRelease::Track(_) => false
                }
            })
    }

    /// Whether at least one m3u playlist was requested to be generated somewhere.
    pub fn m3u_requested(&self) -> bool {
        self.artists.iter().any(|artist| artist.m3u) ||
        self.catalogs.iter().any(|catalog| catalog.m3u) ||
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => multitrack.m3u,
                    ProcRelease::Track(_) => false
                }
            })
    }

    /// Whether at least one platform integration (= tags for link previews or
    /// content embeds) was requested to be generated somewhere.
    pub fn platform_integration_requested(&self) -> bool {
        self.artists.iter().any(|artist| artist.platform_integration.enabled()) ||
        self.catalogs.iter().any(|catalog| catalog.platform_integration.enabled()) ||
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => multitrack.platform_integration.enabled(),
                    ProcRelease::Track(track) => track.platform_integration.enabled()
                }
            })
    }

    /// All artists in the catalog that are not unlisted
    pub fn public_artists(&self) -> Vec<&ProcArtist> {
        self.artists
            .iter()
            .filter_map(|artist| {
                match artist.unlisted {
                    true => None,
                    false => Some(artist)
                }
            })
            .collect()
    }

    pub fn public_releases<'a>(&'a self) -> Vec<ProcReleaseRef<'a>> {
        let mut releases = Vec::new();

        for release in &self.releases {
            match release {
                ProcRelease::Multitrack(multitrack) => {
                    if !multitrack.unlisted {
                        let release = ProcReleaseRef::Multitrack(multitrack);
                        releases.push(release);
                    }
                }
                ProcRelease::Track(track) => {
                    if !track.unlisted {
                        let release = ProcReleaseRef::Track(track);
                        releases.push(release);
                    }
                }
            }
        }

        releases
    }

    pub fn public_releases_for_artist<'a>(
        &'a self,
        artist: &str
    ) -> Vec<ProcReleaseRef<'a>> {
        let mut releases = Vec::new();

        for release in &self.releases {
            match release {
                ProcRelease::Multitrack(multitrack) => {
                    if !multitrack.unlisted &&
                        multitrack.main_artists
                            .iter()
                            .any(|main_artist| *main_artist == artist)
                    {
                        let release = ProcReleaseRef::Multitrack(multitrack);
                        releases.push(release);
                    }
                }
                ProcRelease::Track(track) => {
                    if !track.unlisted &&
                        track.artists
                            .iter()
                            .any(|track_artist| *track_artist == artist)
                    {
                        let release = ProcReleaseRef::Track(track);
                        releases.push(release);
                    }
                }
            }
        }

        releases
    }

    /// Returns a "flattened" list of all tracks in the catalog,
    /// in no particular order.
    pub fn public_tracks<'a>(&'a self) -> Vec<ProcTrackWithMultitrackContext<'a>> {
        let mut tracks = Vec::new();

        for release in &self.releases {
            match release {
                ProcRelease::Multitrack(multitrack) => {
                    if !multitrack.unlisted {
                        for track in &multitrack.tracks {
                            if !track.unlisted {
                                let track_with_multitrack_context = ProcTrackWithMultitrackContext {
                                    multitrack: Some(multitrack),
                                    track
                                };

                                tracks.push(track_with_multitrack_context);
                            }
                        }
                    }
                }
                ProcRelease::Track(track) => {
                    if !track.unlisted {
                        let track_with_multitrack_context = ProcTrackWithMultitrackContext {
                            multitrack: None,
                            track
                        };

                        tracks.push(track_with_multitrack_context);
                    }
                }
            }
        }

        tracks
    }

    pub fn public_tracks_for_artist<'a>(&'a self, artist: &str) -> Vec<ProcTrackWithMultitrackContext<'a>> {
        let mut tracks = Vec::new();

        for release in &self.releases {
            match release {
                ProcRelease::Multitrack(multitrack) => {
                    if !multitrack.unlisted {
                        let is_release_main_artist = multitrack.main_artists
                            .iter()
                            .any(|main_artist| *main_artist == artist);

                        for track in &multitrack.tracks {
                            if !track.unlisted &&
                                (
                                    is_release_main_artist ||
                                    track.artists
                                        .iter()
                                        .any(|track_artist| *track_artist == artist)
                                )
                            {
                                let track_with_multitrack_context = ProcTrackWithMultitrackContext {
                                    multitrack: Some(multitrack),
                                    track
                                };

                                tracks.push(track_with_multitrack_context);
                            }
                        }
                    }
                }
                ProcRelease::Track(track) => {
                    if !track.unlisted &&
                        track.artists
                            .iter()
                            .any(|track_artist| *track_artist == artist)
                    {
                        let track_with_multitrack_context = ProcTrackWithMultitrackContext {
                            multitrack: None,
                            track
                        };

                        tracks.push(track_with_multitrack_context);
                    }
                }
            }
        }

        tracks
    }

    /// Whether at least one multitrack or track uses unlock codes for
    /// downloads.
    pub fn unlock_requested(&self) -> bool {
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => {
                        matches!(multitrack.download_access, DownloadAccessBundle::Code { .. }) ||
                        multitrack.tracks
                            .iter()
                            .any(|track| {
                                matches!(track.download_access, DownloadAccessBundle::Code { .. })
                            })
                    }
                    ProcRelease::Track(track) => {
                        matches!(track.download_access, DownloadAccessBundle::Code { .. })
                    }
                }
            })
    }
}

impl ProcCover {
    pub fn all_assets(&self) -> Vec<&ProcCoverAsset> {
        let mut assets = Vec::with_capacity(4);

        assets.push(&self.max_160);
        if let Some(asset) = &self.max_320 { assets.push(asset); }
        if let Some(asset) = &self.max_480 { assets.push(asset); }
        if let Some(asset) = &self.max_800 { assets.push(asset); }
        if let Some(asset) = &self.max_1280 { assets.push(asset); }

        assets
    }

    pub fn from(
        content_hash: String,
        context: &Context,
        cover_assets: &CoverAssets,
        description: Option<String>
    ) -> ProcCover {
            let max_160 = ProcCoverAsset::from(&cover_assets.max_160, context);

            let max_320 = cover_assets.max_320
                .as_ref()
                .map(|cover_asset| ProcCoverAsset::from(cover_asset, context));

            let max_480 = cover_assets.max_480
                .as_ref()
                .map(|cover_asset| ProcCoverAsset::from(cover_asset, context));

            let max_800 = cover_assets.max_800
                .as_ref()
                .map(|cover_asset| ProcCoverAsset::from(cover_asset, context));

            let max_1280 = cover_assets.max_1280
                .as_ref()
                .map(|cover_asset| ProcCoverAsset::from(cover_asset, context));


        ProcCover {
            content_hash,
            description,
            max_160,
            max_320,
            max_480,
            max_800,
            max_1280
        }
    }

    pub fn from_procedural(
        content_hash: String,
        context: &Context,
        procedural_cover_mutable: &ProceduralCoverMutable
    ) -> ProcCover {
        let max_160 = ProcCoverAsset::from_procedural(
            context,
            120,
            &procedural_cover_mutable.asset_120
        );

        let max_320 = Some(ProcCoverAsset::from_procedural(
            context,
            240,
            &procedural_cover_mutable.asset_240
        ));

        let max_480 = Some(ProcCoverAsset::from_procedural(
            context,
            480,
            &procedural_cover_mutable.asset_480
        ));

        let max_800 = Some(ProcCoverAsset::from_procedural(
            context,
            720,
            &procedural_cover_mutable.asset_720
        ));

        let max_1280 = None;

        ProcCover {
            content_hash,
            description: None,
            max_160,
            max_320,
            max_480,
            max_800,
            max_1280
        }
    }

    pub fn largest(&self) -> &ProcCoverAsset {
        if let Some(max_1280) = &self.max_1280 {
            max_1280
        } else if let Some(max_800) = &self.max_800 {
            max_800
        } else if let Some(max_480) = &self.max_480 {
            max_480
        } else if let Some(max_320) = &self.max_320 {
            max_320
        } else {
            &self.max_160
        }
    }
}

impl ProcCoverAsset {
    pub fn from(cover_asset: &CoverAsset, context: &Context) -> ProcCoverAsset {
        ProcCoverAsset {
            path: context.cache_dir.join(&cover_asset.filename),
            edge_size: cover_asset.edge_size,
            size: cover_asset.filesize_bytes
        }
    }

    pub fn from_procedural(
        context: &Context,
        edge_size: u32,
        procedural_cover_asset: &ProceduralCoverAsset
    ) -> ProcCoverAsset {
        ProcCoverAsset {
            path: context.cache_dir.join(&procedural_cover_asset.filename),
            edge_size,
            size: procedural_cover_asset.filesize_bytes
        }
    }
}

impl ProcExtra {
    pub fn from(
        context: &Context,
        extra: &Extra
    ) -> ProcExtra {
        ProcExtra {
            path: context.site_dir.join(&extra.file_meta.path),
            sanitized_filename: extra.sanitized_filename.clone(),
            size: extra.file_meta.size
        }
    }
}

impl ProcFeedImage {
    pub fn from(
        content_hash: String,
        context: &Context,
        description: Option<String>,
        feed_image_asset: &FeedImageAsset
    ) -> ProcFeedImage {
        ProcFeedImage {
            content_hash,
            description,
            edge_size: feed_image_asset.edge_size,
            path: context.cache_dir.join(&feed_image_asset.filename),
            size: feed_image_asset.filesize_bytes,
        }
    }
}

impl ProcMultitrack {
    pub fn download_assets_available(&self) -> bool {
        !self.archives.is_empty() ||
        (self.extra_downloads.enabled() && !self.extras.is_empty())
    }

    pub fn longest_track_duration(&self) -> f32 {
        let mut longest_track_duration = 0.0;
        for track in &self.tracks {
            if let Some(track_audio) = &track.audio {
                if track_audio.duration > longest_track_duration {
                    longest_track_duration = track_audio.duration;
                }
            }
        }
        longest_track_duration
    }

    pub fn public_tracks(&self) -> Vec<ProcTrack> {
        self.tracks
            .iter()
            .filter(|track| !track.unlisted)
            .map(|track| track.clone())
            .collect::<Vec<ProcTrack>>()
    }

    /// Returns true if there is at least one track on this release on
    /// which the artist(s) differ from the other tracks.
    pub fn varying_track_artists(&self) -> bool {
        let mut track_iterator = self.tracks.iter();

        if let Some(first_track) = track_iterator.next() {
            while let Some(other_track) = track_iterator.next() {
                // Below we use a two-way check to ensure artists match
                // between the first track and another track. Although a
                // simpler check would handle 99% of cases, this more
                // elaborate check correctly handles rarer cases like an
                // artist appearing twice (not sensible and probably not
                // possible, but just in case) or artists being the same but
                // in different order.

                // Does any of the track artists on the first track NOT appear
                // on this subsequent other track?
                for first_track_artist in &first_track.artists {
                    if !other_track.artists
                        .iter()
                        .any(|other_track_artist| other_track_artist != first_track_artist) {
                        return true;
                    }
                }

                // Does any of the track artists on this subsequent other
                // track NOT appear on the first track? (inverse of above)
                for other_track_artist in &other_track.artists {
                    if !first_track.artists
                        .iter()
                        .any(|first_track_artist| first_track_artist != other_track_artist) {
                        return true;
                    }
                }
            }
        }

        false
    }
}

impl<'a> ProcReleaseRef<'a> {
    pub fn cmp_latest_release_date(
        a: &ProcReleaseRef,
        b: &ProcReleaseRef,
        direction: SortDirection
    ) -> Ordering {
        let ordering = a.latest_release_date().cmp(&b.latest_release_date());
        direction.orient(ordering)
    }

    pub fn latest_release_date(&self) -> Option<NaiveDate> {
        match self {
            ProcReleaseRef::Multitrack(multitrack) => multitrack.release_date,
            ProcReleaseRef::Track(track) => track.release_date
        }
    }
}

impl ProcSiteAsset {
    pub fn from(site_asset: &SiteAsset) -> ProcSiteAsset {
        ProcSiteAsset {
            content_hash: site_asset.hash.as_url_safe_base64(),
            filename: site_asset.filename.clone(),
            path: site_asset.path.clone()
        }
    }
}

impl ProcSiteMetadata {
    pub fn from(site_metadata: &SiteMetadata) -> ProcSiteMetadata {
        let tokens = site_metadata.tokens
            .iter()
            .map(|token| {
                match token {
                    SiteMetadataToken::ResolvedSiteAsset { filename, hash } => {
                        ProcSiteMetadataToken::SiteAsset {
                            filename: filename.clone(),
                            hash: hash.clone()
                        }
                    }
                    SiteMetadataToken::Markup(markup) => {
                        ProcSiteMetadataToken::Markup(markup.clone())
                    }
                    SiteMetadataToken::UnresolvedSiteAsset(_) => {
                        // No unresolved tokens should be left when this is called.
                        // (responsibility of the caller)
                        unimplemented!()
                    }
                }
            })
            .collect::<Vec<ProcSiteMetadataToken>>();

        ProcSiteMetadata {
            tokens
        }
    }
}

impl ProcTheme {
    // TODO: Clean up/follow up. Maybe implement a fallback dark_vars_hsl scheme?
    pub fn print_light_vars_hsl(paint: &ProcThemePaint) -> String {
        let background_1_lightness = ThemeVarsHsl::BACKGROUND_1_LIGHTNESS;
        let background_2_lightness = ThemeVarsHsl::BACKGROUND_2_LIGHTNESS;
        let background_3_lightness = ThemeVarsHsl::BACKGROUND_3_LIGHTNESS;
        let background_accent_lightness = ThemeVarsHsl::BACKGROUND_ACCENT_LIGHTNESS;
        let background_middleground_lightness = ThemeVarsHsl::BACKGROUND_MIDDLEGROUND_LIGHTNESS;
        let foreground_1_focus_variable = ThemeVarsHsl::FOREGROUND_1_FOCUS;
        let foreground_1_lightness = ThemeVarsHsl::FOREGROUND_1_LIGHTNESS;
        let foreground_2_lightness = ThemeVarsHsl::FOREGROUND_2_LIGHTNESS;
        let foreground_3_focus_variable = ThemeVarsHsl::FOREGROUND_3_FOCUS;
        let foreground_3_lightness = ThemeVarsHsl::FOREGROUND_3_LIGHTNESS;
        let foreground_accent_lightness = ThemeVarsHsl::FOREGROUND_ACCENT_LIGHTNESS;
        let foreground_middleground_lightness = ThemeVarsHsl::FOREGROUND_MIDDLEGROUND_LIGHTNESS;
        let middleground_lightness = ThemeVarsHsl::MIDDLEGROUND_LIGHTNESS;
        let middleground_accent_lightness = ThemeVarsHsl::BACKGROUND_ACCENT_LIGHTNESS;

        let bg_overlay = match paint.background_image.is_some() {
            true => {
                let background_overlay_alpha = 100 - paint.background_alpha;
                format!("--bg-overlay: hsl(0 0% {background_1_lightness}% / {background_overlay_alpha}%);")
            }
            false => String::new()
        };

        formatdoc!(r#"
            {bg_overlay}
            --bg-1: hsl(0 0% {background_1_lightness}%);
            --bg-1-90: hsl(0 0% {background_1_lightness}% / 90%);
            --bg-1-overlay: hsl(0 0% {background_1_lightness}% / 80%);
            --bg-2: hsl(0 0% {background_2_lightness}%);
            --bg-2-overlay: hsl(0 0% {background_2_lightness}% / 80%);
            --bg-3: hsl(0 0% {background_3_lightness}%);
            --bg-acc: hsl(0 0% {background_accent_lightness}%);
            --bg-acc-overlay: hsl(0 0% {background_accent_lightness}% / 80%);
            --bg-mg: hsl(0 0% {background_middleground_lightness}%);
            --fg-1: hsl(0 0% {foreground_1_lightness}%);
            --fg-1-focus: var({foreground_1_focus_variable});
            --fg-1-veil: hsl(0 0% {foreground_1_lightness}% / var(--veil-a));
            --fg-2: hsl(0 0% {foreground_2_lightness}%);
            --fg-3: hsl(0 0% {foreground_3_lightness}%);
            --fg-3-focus: var({foreground_3_focus_variable});
            --fg-acc: hsl(0 0% {foreground_accent_lightness}%);
            --fg-mg: hsl(0 0% {foreground_middleground_lightness}%);
            --mg: hsl(0 0% {middleground_lightness}%);
            --mg-acc: hsl(0 0% {middleground_accent_lightness}%);
            --mg-acc-overlay: hsl(0 0% {middleground_accent_lightness}% / 80%);
        "#)
    }

    pub fn print_vars_oklch(
        base: ThemeBase,
        paint: &ProcThemePaint,
        prefix: &str
    ) -> String {
        let oklch = |l: f32, c: f32, h: u16| format!("oklch({l}% {c}% {h})");
        let oklcha = |l: f32, c: f32, h: u16, a: f32| format!("oklch({l}% {c}% {h} / {a}%)");

        fn pick_from_range(factor: u8, variable: &Range<f32>) -> f32 {
            variable.start + (factor as f32 / 100.0) * (variable.end - variable.start)
        }

        let background_1_lightness = pick_from_range(paint.dynamic_range, &base.vars().background_1_lightness_range);
        let background_2_lightness = pick_from_range(paint.dynamic_range, &base.vars().background_2_lightness_range);
        let background_3_lightness = pick_from_range(paint.dynamic_range, &base.vars().background_3_lightness_range);
        let background_accent_lightness = pick_from_range(paint.accent_brightening, &base.vars().background_accent_lightness_range);
        let background_middleground_lightness = pick_from_range(paint.dynamic_range, &base.vars().background_middleground_lightness_range);
        let foreground_1_lightness = base.vars().foreground_1_lightness;
        let foreground_2_lightness = base.vars().foreground_2_lightness;
        let foreground_3_lightness = base.vars().foreground_3_lightness;
        let foreground_accent_lightness = base.vars().foreground_accent_lightness;
        let foreground_middleground_lightness = base.vars().foreground_middleground_lightness;
        let middleground_accent_lightness = pick_from_range(paint.accent_brightening, &base.vars().middleground_accent_lightness_range);
        let middleground_lightness = base.vars().middleground_lightness;
        let veil_alpha = pick_from_range(paint.dynamic_range, &base.vars().veil_alpha_range);

        let bg_overlay = match paint.background_image.is_some() {
            true => {
                let background_overlay_alpha = 100 - paint.background_alpha;
                let bg_overlay = oklcha(
                    background_1_lightness,
                    paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_1_lightness),
                    paint.base_hue,
                    background_overlay_alpha as f32
                );
                format!("--{prefix}bg-overlay: {bg_overlay};")
            }
            false => String::new()
        };

        let bg_1 = oklch(
            background_1_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_1_lightness),
            paint.base_hue
        );

        let bg_1_90 = oklcha(
            background_1_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_1_lightness),
            paint.base_hue,
            90.0
        );

        let bg_1_overlay = oklcha(
            background_1_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_1_lightness),
            paint.base_hue,
            80.0
        );

        let bg_2 = oklch(
            background_2_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_2_lightness),
            paint.base_hue
        );

        let bg_2_overlay = oklcha(
            background_2_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_2_lightness),
            paint.base_hue,
            80.0
        );

        let bg_3 = oklch(
            background_3_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_3_lightness),
            paint.base_hue
        );

        let bg_acc = oklch(
            background_accent_lightness,
            // TODO: accent_chroma used to bypass the chroma_attenuator attenuation (when
            //       it was not assigned from the fallback source of base_chroma) – check if the
            //       new behavior (which ALWAYS applies the attenuator) is problematic or somehow
            //       too different.
            paint.accent_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_accent_lightness),
            paint.accent_hue
        );

        let bg_acc_overlay = oklcha(
            background_accent_lightness,
            // TODO: accent_chroma used to bypass the chroma_attenuator attenuation (when
            //       it was not assigned from the fallback source of base_chroma) – check if the
            //       new behavior (which ALWAYS applies the attenuator) is problematic or somehow
            //       too different.
            paint.accent_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_accent_lightness),
            paint.accent_hue,
            80.0
        );

        let bg_mg = oklch(
            background_middleground_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(background_middleground_lightness),
            paint.base_hue
        );

        let fg_1 = oklch(
            foreground_1_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(foreground_1_lightness),
            paint.base_hue
        );

        let fg_1_focus = format!("var({})", base.vars().foreground_1_focus_variable);
        let fg_1_veil = oklcha(
            foreground_1_lightness,
            0.0,
            0,
            veil_alpha
        );

        let fg_2 = oklch(
            foreground_2_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(foreground_2_lightness),
            paint.base_hue
        );

        let fg_3 = oklch(
            foreground_3_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(foreground_3_lightness),
            paint.base_hue
        );

        let fg_3_focus = format!("var({})", base.vars().foreground_3_focus_variable);
        let fg_acc = oklch(
            foreground_accent_lightness,
            0.0,
            0
        );

        let fg_mg = oklch(
            foreground_middleground_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(foreground_middleground_lightness),
            paint.base_hue
        );

        let mg = oklch(
            middleground_lightness,
            paint.base_chroma as f32 * ThemeVarsOklch::chroma_attenuator(middleground_lightness),
            paint.base_hue
        );

        let mg_acc = oklch(
            middleground_accent_lightness,
            // TODO: accent_chroma used to bypass the chroma_attenuator attenuation (when
            //       it was not assigned from the fallback source of base_chroma) – check if the
            //       new behavior (which ALWAYS applies the attenuator) is problematic or somehow
            //       too different.
            paint.accent_chroma as f32 * ThemeVarsOklch::chroma_attenuator(middleground_accent_lightness),
            paint.accent_hue
        );

        let mg_acc_overlay = oklcha(
            middleground_accent_lightness,
            // TODO: accent_chroma used to bypass the chroma_attenuator attenuation (when
            //       it was not assigned from the fallback source of base_chroma) – check if the
            //       new behavior (which ALWAYS applies the attenuator) is problematic or somehow
            //       too different.
            paint.accent_chroma as f32 * ThemeVarsOklch::chroma_attenuator(middleground_accent_lightness),
            paint.accent_hue,
            80.0
        );

        formatdoc!(r#"
            {bg_overlay}
            --{prefix}bg-1: {bg_1};
            --{prefix}bg-1-90: {bg_1_90};
            --{prefix}bg-1-overlay: {bg_1_overlay};
            --{prefix}bg-2: {bg_2};
            --{prefix}bg-2-overlay: {bg_2_overlay};
            --{prefix}bg-3: {bg_3};
            --{prefix}bg-acc: {bg_acc};
            --{prefix}bg-acc-overlay: {bg_acc_overlay};
            --{prefix}bg-mg: {bg_mg};
            --{prefix}fg-1: {fg_1};
            --{prefix}fg-1-focus: {fg_1_focus};
            --{prefix}fg-1-veil: {fg_1_veil};
            --{prefix}fg-2: {fg_2};
            --{prefix}fg-3: {fg_3};
            --{prefix}fg-3-focus: {fg_3_focus};
            --{prefix}fg-acc: {fg_acc};
            --{prefix}fg-mg: {fg_mg};
            --{prefix}mg: {mg};
            --{prefix}mg-acc: {mg_acc};
            --{prefix}mg-acc-overlay: {mg_acc_overlay};
        "#)
    }

    pub fn stylesheet_filename(&self) -> String {
        format!("theme-{}.css", url_safe_hash_base64(self))
    }
}

impl ProcTrack {
    pub fn download_assets_available(&self) -> bool {
        self.audio
            .as_ref()
            .is_some_and(|audio|
                audio.assets.iter().any(|asset| asset.download)
            ) ||
        (self.extra_downloads.separate() && !self.extras.is_empty())
    }
}
