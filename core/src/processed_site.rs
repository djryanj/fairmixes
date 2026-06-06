// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Ordering;
use std::path::PathBuf;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::{
    Asset,
    AudioFormat,
    Context,
    CoverAsset,
    CoverAssets,
    Extra,
    Multitrack,
    PodcastCategory,
    ProcAudioFormat,
    ProcMultitrack,
    ProcTrack,
    ProceduralCoverAsset,
    ProceduralCoverMutable,
    SortDirection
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
pub struct ProcPodcastMeta {
    pub categories: Vec<PodcastCategory>,
    pub explicit: bool
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum ProcRelease {
    Multitrack(ProcMultitrack),
    Track(ProcTrack)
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

        for track in multitrack.public_tracks_unsorted() {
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

impl Default for ProcPodcastMeta {
    fn default() -> ProcPodcastMeta {
        ProcPodcastMeta {
            categories: Vec::new(),
            explicit: false
        }
    }
}

impl ProcRelease {
    pub fn cmp_released_then_title(
        a: &ProcRelease,
        b: &ProcRelease,
        direction: SortDirection
    ) -> Ordering {
        match (a.released(), b.released()) {
            (Some(a_released), Some(b_released)) => {
                let ordering = a_released.cmp(&b_released);
                direction.orient(ordering)
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => ProcRelease::cmp_title(a, b, direction)
        }
    }

    pub fn cmp_title(
        a: &ProcRelease,
        b: &ProcRelease,
        direction: SortDirection
    ) -> Ordering {
        let ordering = a.title().cmp(&b.title());
        direction.orient(ordering)
    }

    pub fn homepage(&self) -> bool {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.homepage,
            ProcRelease::Track(track) => track.homepage
        }
    }

    pub fn local_page(&self) -> bool {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.local_page,
            ProcRelease::Track(track) => track.local_page
        }
    }

    pub fn released(&self) -> Option<NaiveDate> {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.released,
            ProcRelease::Track(track) => track.released
        }
    }

    pub fn searchable(&self) -> bool {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.searchable,
            ProcRelease::Track(track) => track.searchable
        }
    }

    pub fn title(&self) -> &str {
        match self {
            ProcRelease::Multitrack(multitrack) => &multitrack.title,
            ProcRelease::Track(track) => &track.title
        }
    }

    pub fn unlisted(&self) -> bool {
        match self {
            ProcRelease::Multitrack(multitrack) => multitrack.unlisted,
            ProcRelease::Track(track) => track.unlisted
        }
    }
}
