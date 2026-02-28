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
mod catalog_group;
mod catalog_subdir;
mod context;
mod cover_generator;
mod debug;
mod decode;
mod deploy;
mod directory;
mod download_format;
mod downloads;
mod fair_dir;
mod favicon;
mod feeds;
mod ffmpeg;
mod heuristic_filename_meta;
mod idle_subdir;
mod image;
mod link;
mod locale;
mod manifest;
mod markdown;
mod permalink;
mod podcast;
mod preprocessor;
mod price;
mod procedural_cover;
mod processed_catalog;
mod processing;
mod propagation;
mod release;
mod release_group;
mod release_subdir;
mod rsync;
mod site_metadata;
mod site_propagation;
mod site_url;
mod sort;
mod source_dir;
mod source_file_signature;
mod streaming_quality;
mod tag_meta;
mod tags;
mod theme;
mod track;
mod track_numbering;
mod util;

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
use catalog::pick_best_cover_image;
use cover_generator::CoverGenerator;
use decode::DecodeResult;
use downloads::{DownloadAccess, ExtraDownloads};
use fair_dir::FairDir;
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
use markdown::HtmlAndStripped;
use permalink::{Permalink, PermalinkUsage};
use podcast::{
    PodcastPropagating,
    PodcastPropagatingIn,
    PodcastPropagatingInOut,
    PodcastPropagatingOut,
    PodcastPropagatingThrough
};
use procedural_cover::{
    ProceduralCover,
    ProceduralCoverAsset,
    ProceduralCoverMutable,
    ProceduralCoverSnapshot
};
use release::Extra;
use site_metadata::{SiteAsset, SiteMetadata, SiteMetadataToken};
use source_file_signature::{FileMeta, SourceHash};
use streaming_quality::StreamingQuality;
use tag_meta::TagMeta;
use tags::{ImageEmbed, TagAgenda};
use track_numbering::TrackNumbering;

pub use artist::Artist;
pub use audio_format_family::AudioFormatFamily;
pub use cache::{Cache, CacheOptimization};
pub use catalog::{
    Catalog,
    FlatReleaseArc,
    FlatReleaseRef,
    GetAny,
    UpdateError
};
pub use catalog_group::CatalogGroup;
pub use catalog_subdir::CatalogSubdir;
pub use context::Context;
pub use debug::debug_catalog;
pub use deploy::deploy;
pub use directory::{
    InvalidDir,
    ValidDir
};
pub use download_format::DownloadFormat;
pub use downloads::DownloadAccessBundle;
pub use favicon::Favicon;
pub use feeds::Feeds;
pub use idle_subdir::IdleSubdir;
pub use image::{DescribedImage, FeedImageAsset};
pub use link::Link;
pub use locale::Locale;
pub use podcast::PodcastCategory;
pub use preprocessor::preprocess;
pub use price::Price;
pub use processed_catalog::{
    ProcArchive,
    ProcArtist,
    ProcArtistImage,
    ProcArtistImageAsset,
    ProcAudio,
    ProcAudioAsset,
    ProcAudioFormat,
    ProcBackgroundAsset,
    ProcCatalog,
    ProcCover,
    ProcCoverAsset,
    ProcExtra,
    ProcFeedImage,
    ProcFlatRelease,
    ProcFlatReleaseRef,
    ProcPodcastMeta,
    ProcRelease,
    ProcSiteAsset,
    ProcSiteMetadata,
    ProcSiteMetadataToken,
    ProcTheme,
    ProcThemePaint,
    ProcTrack,
    ProcTrackWithReleaseContext
};
pub use processing::{
    Processing,
    ProcessingMessageCategory,
    Reporter
};
pub use propagation::{
    NonPropagatingInOut,
    NonPropagatingOut,
    Origin,
    Propagating,
    PropagatingIn,
    PropagatingInOut,
    PropagatingOut,
    PropagatingThrough,
    Propagation
};
pub use release::{Presentation, Release};
pub use release_group::ReleaseGroup;
pub use release_subdir::ReleaseSubdir;
pub use site_propagation::{
    Scope,
    SitePropagatingProp,
    SitePropagatingProps,
    SiteTracedValue
};
pub use site_url::SiteUrl;
pub use sort::SortDirection;
pub use source_dir::SourceDir;
pub use tags::TagMapping;
pub use theme::{
    ThemeBase,
    ThemeFont,
    ThemeMode,
    ThemePaint,
    ThemePropagating,
    ThemePropagatingIn,
    ThemePropagatingInOut,
    ThemePropagatingOut,
    ThemePropagatingThrough,
    ThemeResolved,
    ThemeVarsHsl,
    ThemeVarsOklch,
    Waveforms
};
pub use track::Track;
pub use track_numbering::TrackNumber;
