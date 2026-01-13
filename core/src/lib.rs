// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

#[macro_use]
mod message;

mod archives;
mod artist;
mod asset;
mod audio_format;
mod audio_meta;
mod build;
mod cache;
mod catalog;
mod cover_generator;
mod debug;
mod decode;
mod deploy;
mod download_format;
mod downloads;
mod fair_dir;
mod favicon;
mod feeds;
mod ffmpeg;
mod heuristic_audio_meta;
mod image;
mod link;
mod locale;
mod manifest;
mod markdown;
mod permalink;
mod price;
mod release;
mod rsync;
mod site_metadata;
mod site_url;
mod source_file_signature;
mod streaming_quality;
mod tags;
mod theme;
mod track;
mod track_numbering;
mod transcodes;

pub mod server;
pub mod util;

use archives::{Archive, Archives, ArchivesRc};
use asset::{Asset, AssetIntent};
use audio_format::{AudioFormat, AudioFormatFamily};
use audio_meta::AudioMeta;
use cache::View;
use cover_generator::{CoverGenerator, ProceduralCover, ProceduralCoverAsset, ProceduralCoverRc};
use downloads::{DownloadAccessOption, ExtraDownloads};
use fair_dir::FairDir;
use heuristic_audio_meta::HeuristicAudioMeta;
use crate::image::{Image, ImageProcessor, ImageRc, ImageRcView};
use locale::Locale;
use manifest::{LocalOptions, Overrides};
use markdown::HtmlAndStripped;
use permalink::{Permalink, PermalinkUsage};
use release::Extra;
use site_metadata::{SiteAsset, SiteMetadata};
use source_file_signature::{FileMeta, SourceHash};
use streaming_quality::StreamingQuality;
use tags::{ImageEmbed, TagAgenda};
use track_numbering::TrackNumbering;
use transcodes::{Transcode, Transcodes, TranscodesRc, TranscodesRcView};

pub use artist::{Artist, ArtistRc};
pub use build::{Build, PostBuildAction};
pub use cache::{Cache, CacheOptimization};
pub use catalog::Catalog;
pub use debug::debug_catalog;
pub use deploy::deploy;
pub use download_format::DownloadFormat;
pub use downloads::DownloadAccess;
pub use favicon::Favicon;
pub use feeds::Feeds;
pub use crate::image::{DescribedImage, FeedImageAsset, ImgAttributes, OpenGraphImage};
pub use link::Link;
pub use price::Price;
pub use release::{Release, ReleaseRc};
pub use release::TRACK_NUMBERS;
pub use site_url::SiteUrl;
pub use tags::TagMapping;
pub use theme::{Theme, ThemeBase, ThemeFont, ThemeVarsHsl, ThemeVarsOklch};
pub use track::Track;
