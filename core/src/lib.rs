// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

mod archives;
mod artist;
mod asset;
mod audio;
mod audio_format;
mod audio_format_family;
mod audio_meta;
mod cache;
mod catalog;
mod context;
mod cover_generator;
mod debug;
mod decode;
mod directory;
mod download_format;
mod download_link;
mod downloads;
mod error;
mod external_url;
mod extra_downloads;
mod fair_dir;
mod feeds;
mod ffmpeg;
mod filesystem_safe_string;
mod heuristic_filename_meta;
mod idle_subdir;
mod image;
mod link;
mod locale;
mod manifest;
mod markdown;
mod multitrack;
mod multitrack_subdir;
mod origin;
mod permalink;
mod platform_integration;
mod podcast;
mod preprocessor;
mod price;
mod proc_release;
mod procedural_cover;
mod processed_site;
mod processing;
mod rsync;
mod scope;
mod server_defaults;
mod site;
mod site_group;
mod site_metadata;
mod site_subdir;
mod site_url;
mod sort;
mod source_file_signature;
mod source_path;
mod streaming_quality;
mod tag_meta;
mod tags;
mod theme;
mod track;
mod track_group;
mod track_numbering;
mod track_order;
mod util;
mod universal_settings;
mod url_seed;
mod visibility;

pub mod server;

use archives::{
    Archive,
    Archives,
    ArchivesSnapshot
};
use asset::{Asset, AssetIntent};
use audio::{
    Audio,
    AudioSnapshot,
    AudioView
};
use audio_format::AudioFormat;
use audio_meta::AudioMeta;
use cache::{
    CacheOptimizer,
    MutateStale,
    ReadStale,
    View
};
use decode::DecodeResult;
use fair_dir::FairDir;
use ffmpeg::FFmpeg;
use heuristic_filename_meta::HeuristicFilenameMeta;
use image::{
    ArtistAsset,
    ArtistAssets,
    CoverAsset,
    CoverAssets,
    Image,
    ImageSnapshot,
    ImageView
};
use manifest::{
    Emit,
    Emitter,
    ErrorCollector,
    Manifest,
    UnrecognizedSettingError
};
use markdown::HtmlAndStripped;
use multitrack::Extra;
use permalink::PermalinkUsage;
use procedural_cover::{
    ProceduralCover,
    ProceduralCoverAsset,
    ProceduralCoverMutable,
    ProceduralCoverSnapshot
};
use site::SiteDefaultChains;
use site_metadata::SiteMetadataToken;
use source_file_signature::{FileMeta, SourceHash};
use tags::ImageEmbed;

pub use artist::{
    Artist,
    ArtistDefaultChains,
    ArtistDefaults,
    ArtistSettings,
    ProcArtist,
    ProcArtistImage,
    ProcArtistImageAsset
};
pub use audio::{
    ProcAudio,
    ProcAudioAsset,
    ProcAudioFormat
};
pub use audio_format_family::AudioFormatFamily;
pub use cache::{Cache, CacheOptimization};
pub use catalog::{
    Catalog,
    CatalogDefaultChains,
    CatalogDefaults,
    CatalogSettings,
    ProcCatalog
};
pub use context::Context;
pub use cover_generator::CoverGenerator;
pub use debug::debug_site;
pub use directory::{InvalidDir, ValidDir};
pub use download_format::DownloadFormat;
pub use download_link::DownloadLink;
pub use downloads::{DownloadAccess, DownloadAccessBundle};
pub use error::Error;
pub use external_url::ExternalUrl;
pub use extra_downloads::ExtraDownloads;
pub use fair_dir::{SUPPORTED_AUDIO_EXTENSIONS, SUPPORTED_IMAGE_EXTENSIONS};
pub use feeds::{
    Feed,
    Feeds,
    ProcFeedImage,
    ProcFeeds
};
pub use filesystem_safe_string::FilesystemSafeString;
pub use idle_subdir::IdleSubdir;
pub use image::{FeedImageAsset, ImageReference};
pub use link::Link;
pub use locale::Locale;
pub use manifest::{
    DefaultChain,
    DefaultChainLink,
    DownloadCodes,
    DownloadFormats,
    EnabledBool,
    Flag,
    ImageDescription,
    InvalidTypeTrait,
    MaybeScoped,
    MaybeScopedInvalid,
    MaybeScopedSetting,
    MultilineString,
    ScopedSetting,
    Scoping,
    Setting,
    Synopsis,
    UnrecognizedSetting,
    YesBool
};
pub use multitrack::{
    Multitrack,
    MultitrackDefaultChains,
    MultitrackDefaults,
    MultitrackSettings,
    Presentation,
    ProcMultitrack
};
pub use multitrack_subdir::MultitrackSubdir;
pub use origin::Origin;
pub use permalink::Permalink;
pub use platform_integration::PlatformIntegration;
pub use podcast::{
    PodcastCategory,
    PodcastDefaultChains,
    PodcastDefaults,
    PodcastSettings
};
pub use preprocessor::preprocess;
pub use preprocessor::PreprocessingError;
pub use proc_release::ProcRelease;
pub use price::Price;
pub use processed_site::{
    ProcArchive,
    ProcCover,
    ProcCoverAsset,
    ProcExtra,
    ProcPodcastMeta
};
pub use processing::{
    Cancelled,
    Processing,
    ProcessingMessageCategory,
    Reporter
};
pub use server_defaults::DEFAULT_IP;
pub use server_defaults::{default_ports_display, default_ports_iter};
pub use site::{
    GetAny,
    ProcSite,
    ProcSiteAsset,
    ProcSiteMetadata,
    ProcSiteMetadataToken,
    ReleaseArc,
    ReleaseRef,
    Site,
    SiteCheck,
    SiteSettings,
    UpdateError
};
pub use site_group::SiteGroup;
pub use scope::{DerivedScope, Scope};
pub use site_metadata::{SiteAsset, SiteMetadata};
pub use site_subdir::SiteSubdir;
pub use site_url::SiteUrl;
pub use sort::{Asc, Comparison, Desc, SortDirection};
pub use source_path::SourcePath;
pub use streaming_quality::StreamingQuality;
pub use rsync::sync;
pub use tag_meta::TagMeta;
pub use tags::{
    Retag,
    TagAgenda,
    TagDefaultChains,
    TagDefaults,
    TagMapping,
    TagMode,
    TagSettings
};
pub use theme::{
    OkaPercent,
    OkcPercent,
    OkhDegrees,
    OklPercent,
    Oklch,
    ProcBackgroundAsset,
    ProcTheme,
    ProcThemePaint,
    Theme,
    ThemeBase,
    ThemeDefaultChains,
    ThemeDefaults,
    ThemeFont,
    ThemeMode,
    ThemeOklch,
    ThemePaint,
    ThemeParamsOklch,
    ThemeSettings,
    ThemeVarsHsl,
    Waveforms
};
pub use track::{
    ProcTrack,
    ProcTrackNumber,
    ProcTrackOrder,
    ProcTrackWithMultitrackContext,
    Track,
    TrackDefaultChains,
    TrackDefaults,
    TrackSettings
};
pub use track_group::TrackGroup;
pub use track_numbering::{TrackNumber, TrackNumbering};
pub use track_order::TrackOrder;
pub use universal_settings::UniversalSettings;
pub use url_seed::UrlSeed;
pub use visibility::Visibility;
