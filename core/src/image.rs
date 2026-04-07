// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::ops::Deref;
use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use image_crate::DynamicImage;
use serde_derive::{Serialize, Deserialize};

use faircamp_util::ffs;
use faircamp_util::url_safe_base64;

use crate::{
    Asset,
    AssetIntent,
    CacheOptimizer,
    Context,
    FileMeta,
    MutateStale,
    Processing,
    ProcessingMessageCategory,
    ReadStale,
    Reporter,
    SourceHash,
    View
};

mod artist;
mod feed;
mod processor;
mod release;

use processor::ResizeMode;
use processor::{open_opaque, resize_opaque};

pub use artist::{ArtistAsset, ArtistAssets};
pub use release::{CoverAsset, CoverAssets};

pub use feed::FeedImageAsset;

const BACKGROUND_MAX_EDGE_SIZE: u32 = 1280;
const FEED_MAX_EDGE_SIZE: u32 = 920;

/// Artist/cover images are resized towards certain max widths, e.g. 320, 480, 640.
/// The minimum width version (in the example 320) is always computed.
/// Each other version is only computed if the width of the original image
/// is MIN_OVERSHOOT times larger than the next smaller max width target.
/// I.e. a 460 wide image will be resized to 320 and 460 ("towards" 480) pixels,
/// but a 321 pixels wide image will only be resized to 320 pixels width.
const MIN_OVERSHOOT: f32 = 1.2;

/// Associates an [ImageView] with an image description and the path which the
/// user provided (which may be relative or absolute)
#[derive(Clone, Debug)]
pub struct DescribedImage {
    pub description: Option<String>,
    pub image_view: ImageView,
    pub user_path: String
}

pub struct DesignatedImage<'a> {
    pub description: Option<&'a String>,
    pub image_view: &'a ImageView
}

#[derive(Debug)]
pub struct Image {
    /// Hash of the file content of the source image, with this we
    /// can uniquely identify and re-associate the computed cache
    /// data, no matter where the source file moves.
    pub hash: SourceHash,
    pub mutable: Mutex<ImageMutable>
}

/// Stores the interior (mutable) payload of an image, comprised
/// of compressed/resized assets, the file-content based hash, and
/// views, that is, concrete locations on disk (path) and "in time"
/// (modified time, size) through which the somewhat virtual cache
/// data is concretely requested.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ImageMutable {
    pub artist_assets: Option<ArtistAssets>,
    pub background_asset: Option<Asset>,
    pub cover_assets: Option<CoverAssets>,
    pub feed_asset: Option<FeedImageAsset>,
    pub views: Vec<View>
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ImageSnapshot {
    /// Hash of the file content of the source image, with this we
    /// can uniquely identify and re-associate the computed cache
    /// data, no matter where the source file moves.
    pub hash: SourceHash,
    pub mutable: ImageMutable
}

#[derive(Clone, Debug)]
pub struct ImageView {
    pub file_meta: FileMeta,
    image: Arc<Image>
}

impl DescribedImage {
    pub fn new(
        description: Option<String>,
        image_view: ImageView,
        user_path: String
    ) -> DescribedImage {
        DescribedImage {
            description,
            image_view,
            user_path
        }
    }
}

impl Deref for DescribedImage {
    type Target = ImageView;

    fn deref(&self) -> &ImageView {
        &self.image_view
    }
}

impl<'a> Deref for DesignatedImage<'a> {
    type Target = ImageView;

    fn deref(&self) -> &'a ImageView {
        &self.image_view
    }
}

impl<'a> From<&'a DescribedImage> for DesignatedImage<'a> {
    fn from(described_image: &'a DescribedImage) -> DesignatedImage<'a> {
        DesignatedImage {
            description: described_image.description.as_ref(),
            image_view: &described_image.image_view
        }
    }
}

impl<'a> From<&'a ImageView> for DesignatedImage<'a> {
    fn from(image_view: &'a ImageView) -> DesignatedImage<'a> {
        DesignatedImage {
            description: None,
            image_view
        }
    }
}

impl Image {
    pub fn add_view(&self, file_meta: &FileMeta) {
        let mut mutable = self.mutable.lock().unwrap();
        mutable.views.push(View::new(file_meta.clone()));
    }

    pub fn mark_all_stale(&self, timestamp: DateTime<Utc>) {
        let mut mutable = self.mutable.lock().unwrap();

        if let Some(asset) = mutable.artist_assets.as_mut() { asset.mark_stale(timestamp); }
        if let Some(asset) = mutable.background_asset.as_mut() { asset.mark_stale(timestamp); }
        if let Some(asset) = mutable.cover_assets.as_mut() { asset.mark_stale(timestamp); }
        if let Some(asset) = mutable.feed_asset.as_mut() { asset.mark_stale(timestamp); }

        for view in mutable.views.iter_mut() {
            view.mark_stale(timestamp);
        }
    }

    pub fn new(file_meta: FileMeta, hash: SourceHash) -> Image {
        let mutable = Mutex::new(ImageMutable::new(file_meta));

        Image {
            mutable,
            hash
        }
    }

    pub fn optimize<R: Reporter>(
        &self,
        cache_dir: &Path,
        optimizer: &CacheOptimizer,
        processing: &Processing<R>
    ) -> Result<(), ffs::Error> {
        let mut mutable = self.mutable.lock().unwrap();
        let mut keep_container = false;

        mutable.views.retain(|view| {
            if optimizer.obsolete(view) {
                let path_display = view.file_meta.path.display();
                let message = format!("Removed expired cache view for {path_display}.");

                processing.reporter.report(ProcessingMessageCategory::Cache, message);

                false
            } else {
                true
            }
        });

        let views_context = if mutable.views.is_empty() {
            "without views".to_string()
        } else {
            let paths = mutable.views
                .iter()
                .map(|view| view.file_meta.path.display().to_string())
                .collect::<Vec<String>>()
                .join(", ");

            format!("for {paths}")
        };

        match mutable.background_asset
            .as_ref()
            .map(|asset| optimizer.obsolete(asset)) {
            Some(true) => {
                ffs::remove_file(cache_dir.join(mutable.background_asset.take().unwrap().filename))?;

                let message = format!("Removed cached background image asset {views_context}.");
                processing.reporter.report(ProcessingMessageCategory::Cache, message);
            }
            Some(false) => keep_container = true,
            None => ()
        }

        match mutable.feed_asset
            .as_ref()
            .map(|asset| optimizer.obsolete(asset)) {
            Some(true) => {
                ffs::remove_file(cache_dir.join(mutable.feed_asset.take().unwrap().filename))?;

                let message = format!("Removed cached feed image asset {views_context}.");
                processing.reporter.report(ProcessingMessageCategory::Cache, message);
            }
            Some(false) => keep_container = true,
            None => ()
        }

        match mutable.artist_assets
            .as_ref()
            .map(|assets| optimizer.obsolete(assets)) {
            Some(true) => {
                for asset in mutable.artist_assets.take().unwrap().all() {
                    ffs::remove_file(cache_dir.join(&asset.filename))?;

                    let height = asset.height;
                    let width = asset.width;
                    let message = format!("Removed cached artist image asset {views_context} {height}x{width}.");

                    processing.reporter.report(ProcessingMessageCategory::Cache, message);
                }
            }
            Some(false) => keep_container = true,
            None => ()
        }

        match mutable.cover_assets
            .as_ref()
            .map(|assets| optimizer.obsolete(assets)) {
            Some(true) => {
                for asset in mutable.cover_assets.take().unwrap().all() {
                    ffs::remove_file(cache_dir.join(&asset.filename))?;

                    let edge_size = asset.edge_size;
                    let message = format!("Removed cached cover image asset {views_context} {edge_size}x{edge_size}.");

                    processing.reporter.report(ProcessingMessageCategory::Cache, message);
                }
            }
            Some(false) => keep_container = true,
            None => ()
        }

        if keep_container {
            self
                .to_snapshot(mutable.clone())
                .persist(cache_dir)?;
        } else {
            let snapshot_filename = ImageSnapshot::filename(&self.hash);
            let snapshot_path = cache_dir.join(snapshot_filename);

            // A cache-backed handle for an image does not necessarily persist
            // itself to disk on creation (and might remain unused/empty
            // throughout a build), therefore there might be no snapshot to
            // remove
            if snapshot_path.exists() {
                ffs::remove_file(snapshot_path)?;
            }
        }

        Ok(())
    }

    pub fn report_stale(
        &self,
        num_unused: &mut u32,
        unused_bytesize: &mut u64
    ) {
        let mutable = self.mutable.lock().unwrap();

        let mut report = |asset_option: &Option<Asset>| {
            if let Some(filesize_bytes) = asset_option
                .as_ref()
                .filter(|asset| asset.is_stale())
                .map(|asset| asset.filesize_bytes)
            {
                *num_unused += 1;
                *unused_bytesize += filesize_bytes;
            }
        };

        report(&mutable.background_asset);

        if let Some(filesize_bytes) = &mutable.feed_asset
            .as_ref()
            .filter(|asset| asset.is_stale())
            .map(|asset| asset.filesize_bytes) {
            *num_unused += 1;
            *unused_bytesize += filesize_bytes;
        }

        if let Some(assets) = mutable.artist_assets
            .as_ref()
            .filter(|assets| assets.is_stale()) {
            for asset in &assets.all() {
                *num_unused += 1;
                *unused_bytesize += asset.filesize_bytes;
            }
        }

        if let Some(assets) = mutable.cover_assets
            .as_ref()
            .filter(|assets| assets.is_stale()) {
            for asset in &assets.all() {
                *num_unused += 1;
                *unused_bytesize += asset.filesize_bytes;
            }
        }
    }

    pub fn revive_view(&self, file_meta: &FileMeta) -> bool {
        for view_mut in self.mutable.lock().unwrap().views.iter_mut() {
            if view_mut.file_meta == *file_meta {
                view_mut.unmark_stale();
                return true;
            }
        }

        false
    }

    pub fn to_snapshot(&self, mutable: ImageMutable) -> ImageSnapshot {
        let hash = self.hash.clone();

        ImageSnapshot {
            hash,
            mutable
        }
    }
}

impl ImageMutable {
    pub fn artist_assets<R: Reporter>(
        &mut self,
        context: &Context,
        processing: &Processing<R>,
        source_path: &Path
    ) -> &ArtistAssets {
        if let Some(assets) = self.artist_assets.as_mut() {
            assets.unmark_stale();
        } else {
            let message = format!("{:?} for usage as an artist image", &source_path);
            processing.reporter.report(ProcessingMessageCategory::ImageProcessing, message);

            let absolute_source_path = context.site_dir.join(source_path);
            let dynamic_image = open_opaque(&absolute_source_path);
            let source_width = dynamic_image.width() as f32;

            // Compute fixed sizes.
            // Viewport width < 30rem (480px at 16px font-size) = 100vw/40vw = 2.5
            // Viewport width > 60rem (960px at 16px font-size) = 27rem/12rem = 2.25
            // We therefore approximate it for both by limiting the aspect to 2.25.-2.5

            let resize_mode_fixed_320 = ResizeMode::CoverRectangle {
                max_aspect: 2.5,
                max_width: 320,
                min_aspect: 2.25
            };
            let fixed_max_320 = ImageMutable::compute_artist_asset(context, &dynamic_image, "fixed", resize_mode_fixed_320);

            let fixed_max_480 = if source_width > 320.0 * MIN_OVERSHOOT {
                let resize_mode_fixed_480 = ResizeMode::CoverRectangle {
                    max_aspect: 2.5,
                    max_width: 480,
                    min_aspect: 2.25
                };
                Some(ImageMutable::compute_artist_asset(context, &dynamic_image, "fixed", resize_mode_fixed_480))
            } else {
                None
            };

            let fixed_max_640 = if source_width > 480.0 * MIN_OVERSHOOT {
                let resize_mode_fixed_640 = ResizeMode::CoverRectangle {
                    max_aspect: 2.5,
                    max_width: 640,
                    min_aspect: 2.25
                };
                Some(ImageMutable::compute_artist_asset(context, &dynamic_image, "fixed", resize_mode_fixed_640))
            } else {
                None
            };

            // Compute fluid sizes
            // Viewport width @ 30rem (480px at 16px font-size) = 100vw=30rem/12rem = 2.5
            // Viewport width @ 60rem (960px at 16px font-size) = 100vw=960px/12rem = 5
            // We therefore approximate it for both by limiting the aspect to 2.5-5

            let resize_mode_fluid_640 = ResizeMode::CoverRectangle {
                max_aspect: 5.0,
                max_width: 640,
                min_aspect: 2.5
            };
            let fluid_max_640 = ImageMutable::compute_artist_asset(context, &dynamic_image, "fluid", resize_mode_fluid_640);

            let fluid_max_960 = if source_width > 640.0 * MIN_OVERSHOOT {
                let resize_mode_fluid_960 = ResizeMode::CoverRectangle {
                    max_aspect: 5.0,
                    max_width: 960,
                    min_aspect: 2.5
                };
                Some(ImageMutable::compute_artist_asset(context, &dynamic_image, "fluid", resize_mode_fluid_960))
            } else {
                None
            };

            let fluid_max_1280 = if source_width > 960.0 * MIN_OVERSHOOT {
                let resize_mode_fluid_1280 = ResizeMode::CoverRectangle {
                    max_aspect: 5.0,
                    max_width: 1280,
                    min_aspect: 2.5
                };
                Some(ImageMutable::compute_artist_asset(context, &dynamic_image, "fluid", resize_mode_fluid_1280))
            } else {
                None
            };

            let artist_assets = ArtistAssets {
                fixed_max_320,
                fixed_max_480,
                fixed_max_640,
                fluid_max_640,
                fluid_max_960,
                fluid_max_1280,
                marked_stale: None
            };

            self.artist_assets.replace(artist_assets);
        }

        self.artist_assets.as_ref().unwrap()
    }

    pub fn background_asset<R: Reporter>(
        &mut self,
        build_invocation_time: DateTime<Utc>,
        context: &Context,
        processing: &Processing<R>,
        source_path: &Path
    ) -> &Asset {
        if let Some(asset) = self.background_asset.as_mut() {
            asset.unmark_stale();
        } else {
            let message = format!("{:?} for usage as a background image", &source_path);
            processing.reporter.report(ProcessingMessageCategory::ImageProcessing, message);

            let absolute_source_path = context.site_dir.join(source_path);
            let dynamic_image = open_opaque(&absolute_source_path);

            let resize_mode = ResizeMode::ContainInSquare { max_edge_size: BACKGROUND_MAX_EDGE_SIZE };
            let (filename, _dimensions) = resize_opaque(context, &dynamic_image, resize_mode);

            let asset = Asset::new(
                AssetIntent::Deliverable,
                build_invocation_time,
                context,
                filename,
            );

            self.background_asset.replace(asset);
        }

        self.background_asset.as_ref().unwrap()
    }

    fn compute_artist_asset(
        context: &Context,
        dynamic_image: &DynamicImage,
        format: &str,
        resize_mode: ResizeMode
    ) -> ArtistAsset {
        let (filename, dimensions) = resize_opaque(
            context,
            dynamic_image,
            resize_mode
        );

        let metadata = fs::metadata(context.cache_dir.join(&filename)).unwrap();

        ArtistAsset {
            filename,
            filesize_bytes: metadata.len(),
            format: format.to_string(),
            height: dimensions.1,
            width: dimensions.0
        }
    }

    fn compute_cover_asset(
        context: &Context,
        dynamic_image: &DynamicImage,
        resize_mode: ResizeMode
    ) -> CoverAsset {
        let (filename, dimensions) = resize_opaque(
            context,
            dynamic_image,
            resize_mode
        );

        let metadata = fs::metadata(context.cache_dir.join(&filename)).unwrap();

        CoverAsset {
            edge_size: dimensions.0,
            filename,
            filesize_bytes: metadata.len()
        }
    }

    pub fn cover_assets<R: Reporter>(
        &mut self,
        context: &Context,
        processing: &Processing<R>,
        source_path: &Path
    ) -> &mut CoverAssets {
        if let Some(assets) = self.cover_assets.as_mut() {
            assets.unmark_stale();
        } else {
            let message = format!("{:?} for usage as a cover image", source_path);
            processing.reporter.report(ProcessingMessageCategory::ImageProcessing, message);

            let absolute_source_path = context.site_dir.join(source_path);
            let dynamic_image = open_opaque(&absolute_source_path);
            let source_width = dynamic_image.width() as f32;

            let resize_mode_max_160 = ResizeMode::CoverSquare { edge_size: 160 };
            let max_160 = ImageMutable::compute_cover_asset(context, &dynamic_image, resize_mode_max_160);

            let max_320 = if source_width > 160.0 * MIN_OVERSHOOT {
                let resize_mode_max_320 = ResizeMode::CoverSquare { edge_size: 320 };
                Some(ImageMutable::compute_cover_asset(context, &dynamic_image, resize_mode_max_320))
            } else {
                None
            };

            let max_480 = if source_width > 320.0 * MIN_OVERSHOOT {
                let resize_mode_max_480 = ResizeMode::CoverSquare { edge_size: 480 };
                Some(ImageMutable::compute_cover_asset(context, &dynamic_image, resize_mode_max_480))
            } else {
                None
            };

            let max_800 = if source_width > 480.0 * MIN_OVERSHOOT {
                let resize_mode_max_800 = ResizeMode::CoverSquare { edge_size: 800 };
                Some(ImageMutable::compute_cover_asset(context, &dynamic_image, resize_mode_max_800))
            } else {
                None
            };

            let max_1280 = if source_width > 800.0 * MIN_OVERSHOOT {
                let resize_mode_max_1280 = ResizeMode::CoverSquare { edge_size: 1280 };
                Some(ImageMutable::compute_cover_asset(context, &dynamic_image, resize_mode_max_1280))
            } else {
                None
            };

            let cover_assets = CoverAssets {
                marked_stale: None,
                max_160,
                max_320,
                max_480,
                max_800,
                max_1280
            };

            self.cover_assets.replace(cover_assets);
        }

        self.cover_assets.as_mut().unwrap()
    }

    pub fn cover_assets_unchecked(&self) -> &CoverAssets {
        self.cover_assets.as_ref().unwrap()
    }

    /// Gets or computes a feed asset for this image
    pub fn feed_asset<R: Reporter>(
        &mut self,
        context: &Context,
        processing: &Processing<R>,
        source_path: &Path
    ) -> &mut FeedImageAsset {
        if let Some(asset) = self.feed_asset.as_mut() {
            asset.unmark_stale();
        } else {
            let message = format!("{:?} for usage as a feed image", &source_path);
            processing.reporter.report(ProcessingMessageCategory::ImageProcessing, message);

            let absolute_source_path = context.site_dir.join(source_path);
            let dynamic_image = open_opaque(&absolute_source_path);

            let (filename, dimensions) = resize_opaque(
                context,
                &dynamic_image,
                ResizeMode::ContainInSquare { max_edge_size: FEED_MAX_EDGE_SIZE }
            );

            let edge_size = dimensions.0; // square ratio

            let feed_asset = FeedImageAsset::new(context, edge_size, filename);

            self.feed_asset.replace(feed_asset);
        }

        self.feed_asset.as_mut().unwrap()
    }

    /// Gets the computed feed asset. Only call(ed) at later points in the
    /// build process where we already ensured computation of the asset -
    /// will panic when called before the asset is computed.
    pub fn feed_asset_unchecked(&self) -> &FeedImageAsset {
        self.feed_asset.as_ref().unwrap()
    }

    pub fn new(file_meta: FileMeta) -> ImageMutable {
        ImageMutable {
            artist_assets: None,
            background_asset: None,
            cover_assets: None,
            feed_asset: None,
            views: vec![View::new(file_meta)]
        }
    }
}

impl ImageSnapshot {
    /// Increase version on each change to the data layout of [Image].
    /// This automatically informs the cache not to try to deserialize
    /// manifests that hold old, incompatible data.
    pub const EXTENSION: &'static str = ".image1";

    pub fn deserialize(path: &Path) -> Option<ImageSnapshot> {
        match fs::read(path) {
            Ok(bytes) => bincode::deserialize::<ImageSnapshot>(&bytes).ok(),
            Err(_) => None
        }
    }

    pub fn filename(hash: &SourceHash) -> String {
        let extension = ImageSnapshot::EXTENSION;
        let hash = url_safe_base64(hash.value);

        format!("{hash}{extension}")
    }

    pub fn persist(&self, cache_dir: &Path) -> Result<(), ffs::Error> {
        let filename = ImageSnapshot::filename(&self.hash);
        let serialized = bincode::serialize(self).unwrap();

        ffs::write(cache_dir.join(filename), serialized)
    }

    pub fn to_image(self) -> Image {
        Image {
            hash: self.hash,
            mutable: Mutex::new(self.mutable)
        }
    }
}

impl ImageView {
    pub fn new(file_meta: FileMeta, image: Arc<Image>) -> ImageView {
        ImageView {
            file_meta,
            image
        }
    }
}

impl Deref for ImageView {
    type Target = Image;

    fn deref(&self) -> &Image {
        &self.image
    }
}
