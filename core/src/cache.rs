// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::mem;
use std::path::Path;
use std::sync::Arc;

use chrono::{DateTime, Duration, Utc};
use serde_derive::{Deserialize, Serialize};

use faircamp_util::ffs;
use faircamp_util::{ensure_empty_dir, format_bytes};

use crate::{
    Archives,
    Audio,
    AudioFormatFamily,
    AudioSnapshot,
    AudioView,
    ArchivesSnapshot,
    Context,
    CoverGenerator,
    FileMeta,
    Image,
    ImageSnapshot,
    ImageView,
    PreprocessingError,
    ProceduralCover,
    ProceduralCoverSnapshot,
    Processing,
    ProcessingMessageCategory,
    Reporter,
    SourceHash,
    TagMeta,
    Track
};
use crate::util::string_from_os;

/// This is the name of an empty file created by faircamp in the root of the
/// cache directory. When the entire cache layout (or critical implementation
/// details) change, the cache version can be updated, prompting a complete cache
/// purge and rebuild for site operators picking up the new version of
/// faircamp. More granular cache data invalidation can also be performed at the
/// snapshot level, by updating the version included in the `CACHE_SERIALIZATION_KEY`
/// constant of either of [Archives], [Audio], [Image] or [ProceduralCover]. This latter
/// mechanism should always be preferred, as cache rebuilds are expensive for users!
const CACHE_VERSION_MARKER: &str = "cache1.marker";

#[derive(Debug)]
pub struct Cache {
    pub archives: Vec<Arc<Archives>>,
    /// We register all assets found in the cache here. During cache retrieval
    /// those assets that are used are tagged as such. After cache retrieval
    /// all assets not tagged as used are considered orphaned and removed.
    assets: HashMap<String, bool>,
    pub audio: Vec<Arc<Audio>>,
    pub images: Vec<Arc<Image>>,
    pub procedural_covers: Vec<Arc<ProceduralCover>>,
    /// We register all snapshots found in the cache here. Afterwards we iterate
    /// through all of them, using those with a known snapshot extension
    /// (e.g. ".image1") as entry points for retrieving metadata for
    /// archives, audio, images and procedural covers.
    /// Assets referenced in the snapshots that do not appear in
    /// `assets` mean that the asset reference is corrupt (we then remove
    /// the reference). The other way around, every time we find an asset
    /// we set its `used` flag (the value in the HashMap) to `true`.
    /// At the end of the cache retrieval process we know that all
    /// files in the registry that haven't been tagged as used are orphaned
    /// and can therefore be removed.
    snapshots: Vec<String>
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CacheOptimization {
    Default,
    Delayed,
    Immediate,
    Manual,
    Wipe
}

impl CacheOptimization {
    pub fn key(&self) -> &'static str {
        match self {
            CacheOptimization::Default => "default",
            CacheOptimization::Delayed => "delayed",
            CacheOptimization::Immediate => "immediate",
            CacheOptimization::Manual => "manual",
            CacheOptimization::Wipe => "wipe"
        }
    }
}

impl TryFrom<&str> for CacheOptimization {
    type Error = ();

    fn try_from(key: &str) -> Result<CacheOptimization, ()> {
        match key {
            "default" => Ok(CacheOptimization::Default),
            "delayed" => Ok(CacheOptimization::Delayed),
            // TODO: Problematic/unusable in graphical editor context - follow up
            "immediate" => Ok(CacheOptimization::Immediate),
            "manual" => Ok(CacheOptimization::Manual),
            // TODO: Problematic/unusable in graphical editor context - follow up
            "wipe" => Ok(CacheOptimization::Wipe),
            _ => Err(())
        }
    }
}

pub struct CacheOptimizer {
    invocation_time: DateTime<Utc>,
    optimization: CacheOptimization
}

pub trait MutateStale {
    fn mark_stale(&mut self, invocation_time: DateTime<Utc>);
    fn unmark_stale(&mut self);
}

pub trait ReadStale {
    fn marked_stale(&self) -> &Option<DateTime<Utc>>;
    fn is_stale(&self) -> bool;
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct View {
    pub file_meta: FileMeta,
    marked_stale: Option<DateTime<Utc>>
}

fn recompute_hash<R: Reporter>(
    context: &Context,
    processing: &Processing<R>,
    views: &[View]
) -> Option<SourceHash> {
    for view in views {
        if view.exists(context) {
            let path_display = view.file_meta.path.display();
            let message = format!("Recomputing hash for {path_display} with new algorithm.");
            processing.report(ProcessingMessageCategory::Cache, message);

            let source_hash = SourceHash::new(&context.site_dir.join(&view.file_meta.path));

            return Some(source_hash);
        }
    }

    None
}

impl Cache {
    pub fn mark_all_stale(&self, timestamp: DateTime<Utc>) {
        for archives in &self.archives {
            archives.mark_all_stale(timestamp);
        }

        for audio in &self.audio {
            audio.mark_all_stale(timestamp);
        }

        for image in &self.images {
            image.mark_all_stale(timestamp);
        }

        for procedural_cover in &self.procedural_covers {
            procedural_cover.mutable.lock().unwrap().mark_stale(timestamp);
        }
    }

    fn new() -> Cache {
        Cache {
            archives: Vec::new(),
            assets: HashMap::new(),
            audio: Vec::new(),
            images: Vec::new(),
            procedural_covers: Vec::new(),
            snapshots: Vec::new()
        }
    }

    /// Based on optimization strategy this does varying things:
    /// - Either it completely wipes the cache after a build
    /// - In any other case it always goes through all cached data and
    ///   repersists the snapshots to the cache (note here that this happens
    ///   after the build) to ensure that the `marked_stale` fields get updated
    ///   on disk, as those might change during each build when assets are not
    ///   used.
    /// - For some cache strategies and depending on the time since an asset
    ///   was marked stale, assets are removed in this pass when they are
    ///   unused and considered obsolete
    /// - Lastly, with manual cache optimization a report is printed about all
    ///   currently obsolete assets, so manual action can be taken if desired
    pub fn optimize<R: Reporter>(
        &mut self,
        cache_dir: &Path,
        invocation_time: DateTime<Utc>,
        optimization: CacheOptimization,
        processing: &Processing<R>
    ) -> Result<(), ffs::Error> {
        if optimization == CacheOptimization::Wipe {
            ffs::remove_dir_all(cache_dir)?;

            let message = String::from("Wiped cache");
            processing.report(ProcessingMessageCategory::Cache, message);
        } else {
            let optimizer = CacheOptimizer::new(invocation_time, optimization);

            // TODO: Interesting edge case: What happens if the desktop
            // runs for a long time, then optimizes away stuff at runtime
            // that is still present in the site tree?)

            let mut index = 0;
            while index < self.archives.len() {
                let archives = &self.archives[index];

                let discarded = archives.optimize(
                    cache_dir,
                    &optimizer,
                    processing
                )?;

                if discarded {
                    self.archives.swap_remove(index);
                } else {
                    index += 1;
                }
            }

            let mut index = 0;
            while index < self.audio.len() {
                let audio = &self.audio[index];

                let discarded = audio.optimize(
                    cache_dir,
                    &optimizer,
                    processing
                )?;

                if discarded {
                    self.audio.swap_remove(index);
                } else {
                    index += 1;
                }
            }

            let mut index = 0;
            while index < self.images.len() {
                let image = &self.images[index];

                let discarded = image.optimize(
                    cache_dir,
                    &optimizer,
                    processing
                )?;

                if discarded {
                    self.images.swap_remove(index);
                } else {
                    index += 1;
                }
            }

            let mut index = 0;
            while index < self.procedural_covers.len() {
                let procedural_cover = &self.procedural_covers[index];

                let discarded = procedural_cover.optimize(
                    cache_dir,
                    &optimizer,
                    processing
                )?;

                if discarded {
                    self.procedural_covers.swap_remove(index);
                } else {
                    index += 1;
                }
            }

            if optimization == CacheOptimization::Manual {
                self.report_stale(processing);
            }
        }

        Ok(())
    }

    fn register_files<R: Reporter>(
        &mut self,
        cache_dir: &Path,
        processing: &Processing<R>
    ) -> Result<(), ffs::Error> {
        for dir_entry in ffs::read_dir(cache_dir)? {
            if let Ok(file_type) = dir_entry.file_type() {
                let file_name = string_from_os(dir_entry.file_name());

                if file_type.is_dir() {
                    let message = format!("Removing incompatible cache directory {file_name} - it was probably created with a different version of faircamp.");
                    processing.report(ProcessingMessageCategory::Cache, message);

                    ffs::remove_dir_all(dir_entry.path())?;
                } else if file_type.is_file() {
                    if file_name.ends_with(ArchivesSnapshot::EXTENSION) ||
                        file_name.ends_with(AudioSnapshot::EXTENSION) ||
                        file_name.ends_with(ImageSnapshot::EXTENSION) ||
                        file_name.ends_with(ProceduralCoverSnapshot::EXTENSION)
                    {
                        self.snapshots.push(file_name);
                    } else if file_name != CACHE_VERSION_MARKER {
                        self.assets.insert(file_name, false);
                    }
                } else {
                    let message = format!("Ignoring unsupported cache file {file_name} of type {file_type:?}");
                    processing.report(ProcessingMessageCategory::Cache, message);
                }
            }
        }

        Ok(())
    }

    fn remove_orphaned_assets<R: Reporter>(
        &mut self,
        cache_dir: &Path,
        processing: &Processing<R>
    ) -> Result<(), ffs::Error> {
        for (file_name, used) in self.assets.drain() {
            if !used {
                let message = format!("Removing orphaned cache asset ({file_name})");
                processing.report(ProcessingMessageCategory::Cache, message);

                ffs::remove_file(cache_dir.join(file_name))?;
            }
        }

        Ok(())
    }

    pub fn report_stale<R: Reporter>(
        &self,
        processing: &Processing<R>
    ) {
        let mut num_unused = 0;
        let mut unused_bytesize = 0;

        for archives in &self.archives {
            archives.report_stale(&mut num_unused, &mut unused_bytesize);
        }

        for audio in &self.audio {
            audio.report_stale(&mut num_unused, &mut unused_bytesize);
        }

        for image in &self.images {
            image.report_stale(&mut num_unused, &mut unused_bytesize);
        }

        for procedural_cover in &self.procedural_covers {
            procedural_cover.report_stale(&mut num_unused, &mut unused_bytesize);
        }

        let message = if num_unused > 0 {
            let unused_bytesize_formatted = format_bytes(unused_bytesize);
            // TODO: Hint at GUI option for optimizing the cache (and implement that)
            format!("{num_unused} cached assets were identified as obsolete - you can run 'faircamp --optimize-cache' to remove them and reclaim {unused_bytesize_formatted} of disk space.")
        } else {
            String::from("No cached assets identified as obsolete.")
        };

        processing.report(ProcessingMessageCategory::Cache, message);
    }

    pub fn retrieve<R: Reporter>(
        context: &Context,
        processing: &Processing<R>
    ) -> Result<Cache, ffs::Error> {
        let mut cache = Cache::new();

        let version_marker_file = context.cache_dir.join(CACHE_VERSION_MARKER);

        if version_marker_file.exists() {
            cache.register_files(
                &context.cache_dir,
                processing
            )?;

            cache.retrieve_snapshots(
                context,
                processing
            )?;

            cache.remove_orphaned_assets(
                &context.cache_dir,
                processing
            )?;
        } else {
            if context.cache_dir.exists() {
                let message = String::from("Existing cache data is in an incompatible format (from a different faircamp version), the cache will be purged and regenerated.");
                processing.report(ProcessingMessageCategory::Cache, message);

                ensure_empty_dir(&context.cache_dir)?;
            } else {
                ffs::create_dir_all(&context.cache_dir)?;
            }

            ffs::write(version_marker_file, "")?;
        }

        Ok(cache)
    }

    fn retrieve_archives<R: Reporter>(
        &mut self,
        context: &Context,
        file_name: &str,
        processing: &Processing<R>
    ) -> Result<(), ffs::Error> {
        let snapshot_path = context.cache_dir.join(file_name);

        if let Some(mut archives_snapshot) = ArchivesSnapshot::deserialize(&snapshot_path) {
            let mut dead_references_removed = false;

            archives_snapshot.formats.retain(|archive| {
                if let Some(used) = self.assets.get_mut(&archive.asset.filename) {
                    *used = true;
                    true
                } else {
                    dead_references_removed = true;
                    false
                }
            });

            if !archives_snapshot.formats.is_empty() {
                if dead_references_removed {
                    // Persist corrections so we don't have to re-apply them
                    // next time around
                    archives_snapshot.persist(&context.cache_dir)?;
                }

                self.archives.push(Arc::new(archives_snapshot.into_archives()));
            } else {
                // No single cached asset present, we throw away the snapshot
                ffs::remove_file(&snapshot_path)?;
            }
        } else {
            let message = format!("Removing incompatible archives cache snapshot ({file_name}) - it was probably created with a different version of faircamp.");
            processing.report(ProcessingMessageCategory::Cache, message);

            ffs::remove_file(&snapshot_path)?;
        }

        Ok(())
    }

    fn retrieve_audio<R: Reporter>(
        &mut self,
        context: &Context,
        file_name: &str,
        processing: &Processing<R>
    ) -> Result<(), ffs::Error> {
        let snapshot_path = context.cache_dir.join(file_name);

        if let Some(mut audio_snapshot) = AudioSnapshot::deserialize(&snapshot_path) {
            if audio_snapshot.hash.incompatible_version() {
                match recompute_hash(
                    context,
                    processing,
                    &audio_snapshot.mutable.views
                ) {
                    Some(hash) => {
                        audio_snapshot.hash = hash;
                    }
                    None => {
                        let message = format!("Removing audio cache snapshot {file_name} because its hash was incompatible (from a different version of faircamp) and no files were available to recompute it.");
                        processing.report(ProcessingMessageCategory::Cache, message);

                        ffs::remove_file(snapshot_path)?;

                        return Ok(());
                    }
                }
            }

            let mut dead_references_removed = false;

            audio_snapshot.mutable.processed.retain(|processed_audio| {
                if let Some(used) = self.assets.get_mut(&processed_audio.asset.filename) {
                    *used = true;
                    true
                } else {
                    dead_references_removed = true;
                    false
                }
            });

            if dead_references_removed {
                // Persist corrections so we don't have to re-apply them next time around
                audio_snapshot.persist(&context.cache_dir)?;
            }

            self.audio.push(Arc::new(audio_snapshot.into_audio()));
        } else {
            let message = format!("Removing incompatible audio cache snapshot ({file_name}) - it was probably created with a different version of faircamp.");
            processing.report(ProcessingMessageCategory::Cache, message);

            ffs::remove_file(&snapshot_path)?;
        }

        Ok(())
    }

    fn retrieve_image<R: Reporter>(
        &mut self,
        context: &Context,
        file_name: &str,
        processing: &Processing<R>
    ) -> Result<(), ffs::Error> {
        let snapshot_path = &context.cache_dir.join(file_name);

        if let Some(mut image_snapshot) = ImageSnapshot::deserialize(snapshot_path) {
            if image_snapshot.hash.incompatible_version() {
                match recompute_hash(
                    context,
                    processing,
                    &image_snapshot.mutable.views
                ) {
                    Some(hash) => {
                        image_snapshot.hash = hash;
                    }
                    None => {
                        let message = format!("Removing image cache snapshot {file_name} because its hash was incompatible (from a different version of faircamp) and no files were available to recompute it.");
                        processing.report(ProcessingMessageCategory::Cache, message);

                        ffs::remove_file(snapshot_path)?;

                        return Ok(());
                    }
                }
            }

            let mut dead_references_removed = false;

            if let Some(artist_assets) = image_snapshot.mutable.artist_assets.as_mut() {
                let all_assets = artist_assets.all();

                if all_assets.iter().all(|asset| self.assets.contains_key(&asset.filename)) {
                    // All asset references have been verified, mark all as used
                    for asset in all_assets.iter() {
                        *self.assets.get_mut(&asset.filename).unwrap() = true;
                    }
                } else {
                    // If a single artist asset is in a corrupt state (cached file missing)
                    // we drop all artist assets, letting them become orphaned so the cache
                    // removes them afterwards.
                    image_snapshot.mutable.artist_assets = None;
                    dead_references_removed = true;
                }
            }

            if let Some(background_asset) = &image_snapshot.mutable.background_asset {
                if let Some(used) = self.assets.get_mut(&background_asset.filename) {
                    *used = true;
                } else {
                    image_snapshot.mutable.background_asset = None;
                    dead_references_removed = true;
                }
            }

            if let Some(cover_assets) = image_snapshot.mutable.cover_assets.as_mut() {
                let all_assets = cover_assets.all();

                if all_assets.iter().all(|asset| self.assets.contains_key(&asset.filename)) {
                    // All asset references have been verified, mark all as used
                    for asset in all_assets.iter() {
                        *self.assets.get_mut(&asset.filename).unwrap() = true;
                    }
                } else {
                    // If a single cover asset is in a corrupt state (cached file missing)
                    // we drop all cover assets, letting them become orphaned so the cache
                    // removes them afterwards.
                    image_snapshot.mutable.artist_assets = None;
                    dead_references_removed = true;
                }
            }

            if let Some(feed_asset) = &image_snapshot.mutable.feed_asset {
                if let Some(used) = self.assets.get_mut(&feed_asset.filename) {
                    *used = true;
                } else {
                    image_snapshot.mutable.feed_asset = None;
                    dead_references_removed = true;
                }
            }

            if image_snapshot.mutable.artist_assets.is_some() ||
                image_snapshot.mutable.background_asset.is_some() ||
                image_snapshot.mutable.cover_assets.is_some() ||
                image_snapshot.mutable.feed_asset.is_some() {
                if dead_references_removed {
                    // Persist corrections so we don't have to re-apply them next time around
                    image_snapshot.persist(&context.cache_dir)?;
                }

                self.images.push(Arc::new(image_snapshot.to_image()));
            } else {
                // No single cached asset present, we throw away the snapshot
                ffs::remove_file(snapshot_path)?;
            }
        } else {
            let message = format!("Removing incompatible image cache snapshot ({file_name}) - it was probably created with a different version of faircamp.");
            processing.report(ProcessingMessageCategory::Cache, message);

            ffs::remove_file(snapshot_path)?;
        }

        Ok(())
    }

    fn retrieve_procedural_cover<R: Reporter>(
        &mut self,
        context: &Context,
        file_name: &str,
        processing: &Processing<R>
    ) -> Result<(), ffs::Error> {
        let snapshot_path = context.cache_dir.join(file_name);

        if let Some(procedural_cover_snapshot) = ProceduralCoverSnapshot::deserialize(&snapshot_path) {
            if self.assets.contains_key(&procedural_cover_snapshot.mutable.asset_120.filename) &&
                self.assets.contains_key(&procedural_cover_snapshot.mutable.asset_240.filename) &&
                self.assets.contains_key(&procedural_cover_snapshot.mutable.asset_480.filename) &&
                self.assets.contains_key(&procedural_cover_snapshot.mutable.asset_720.filename)
            {
                // All asset references have been verified, mark all as used
                *self.assets.get_mut(&procedural_cover_snapshot.mutable.asset_120.filename).unwrap() = true;
                *self.assets.get_mut(&procedural_cover_snapshot.mutable.asset_240.filename).unwrap() = true;
                *self.assets.get_mut(&procedural_cover_snapshot.mutable.asset_480.filename).unwrap() = true;
                *self.assets.get_mut(&procedural_cover_snapshot.mutable.asset_720.filename).unwrap() = true;

                self.procedural_covers.push(Arc::new(procedural_cover_snapshot.into_procedural_cover()));
            } else {
                // If a single procedural cover asset is in a corrupt state
                // (cached file missing) we drop the entire procedural cover
                // by letting all assets become orphaned so the cache removes
                // them afterwards.

                // Throw away the snapshot
                ffs::remove_file(&snapshot_path)?;
            }
        } else {
            let message = format!("Removing incompatible archives cache snapshot ({file_name}) - it was probably created with a different version of faircamp.");
            processing.report(ProcessingMessageCategory::Cache, message);

            ffs::remove_file(&snapshot_path)?;
        }

        Ok(())
    }

    fn retrieve_snapshots<R: Reporter>(
        &mut self,
        context: &Context,
        processing: &Processing<R>
    ) -> Result<(), ffs::Error> {
        for file_name in mem::take(&mut self.snapshots) {
            if file_name.ends_with(ArchivesSnapshot::EXTENSION) {
                self.retrieve_archives(
                    context,
                    &file_name,
                    processing
                )?;
            } else if file_name.ends_with(AudioSnapshot::EXTENSION) {
                self.retrieve_audio(
                    context,
                    &file_name,
                    processing
                )?;
            } else if file_name.ends_with(ImageSnapshot::EXTENSION) {
                self.retrieve_image(
                    context,
                    &file_name,
                    processing
                )?;
            } else if file_name.ends_with(ProceduralCoverSnapshot::EXTENSION) {
                self.retrieve_procedural_cover(
                    context,
                    &file_name,
                    processing
                )?;
            } else {
                // Snapshots processed here are already prefiltered to have a
                // known extension
                unreachable!()
            }
        }

        Ok(())
    }

    /// This basically checks "Do we have cached download archives with the
    /// hash signature that uniquely identifies the entire dependency graph
    /// of of the release?" (whether we have the image and audio in all
    /// required formats is not yet relevant at this point). If yes they are
    /// returned, otherwise created (but not yet computed).
    pub fn get_or_create_archives(
        &mut self,
        signature: u64
    ) -> Arc<Archives> {
        for archives in &self.archives {
            if archives.signature == signature {
                return Arc::clone(&archives);
            }
        }

        let archives = Arc::new(Archives::new(signature));

        self.archives.push(Arc::clone(&archives));

        archives
    }

    /// Obtain audio by either reviving a view or computing a new
    /// audio instance from scratch. This may fail when we create
    /// a new instance and the decoding fails somehow.
    pub fn get_or_create_audio_view<R: Reporter>(
        &mut self,
        context: &Context,
        extension: &str,
        processing: &Processing<R>,
        source_path: &Path,
    ) -> Result<AudioView, ffs::Error> {
        // First attempt to get existing audio by matching against multiple
        // superficial markers (same relative path in catalog, same filesize,
        // same modified date)

        let file_meta = FileMeta::new(context, source_path);

        for audio in &self.audio {
            if audio.revive_view(&file_meta) {
                let audio_view = AudioView::new(Arc::clone(audio), file_meta);

                return Ok(audio_view);
            }
        }

        // Second, attempt to get existing audio by file content hash matching

        let hash = SourceHash::new(&context.site_dir.join(source_path));

        for audio in &self.audio {
            if audio.hash == hash {
                audio.add_view(&file_meta);

                let audio_view = AudioView::new(Arc::clone(audio), file_meta);

                return Ok(audio_view);
            }
        }

        // Lastly, if no existing audio was found, create and compute a
        // new audio instance

        let tag_meta = TagMeta::extract(
            context,
            extension,
            processing,
            source_path
        )?;

        let audio_format_family = if extension == "m4a" {
            let codec = context.ffmpeg.as_ref().and_then(|ffmpeg| {
                crate::decode::ffmpeg::probe(ffmpeg, &context.site_dir.join(source_path)).ok()
            });

            AudioFormatFamily::from_m4a_codec(codec.as_ref().map(|probe| probe.codec.as_str()))
        } else {
            AudioFormatFamily::from_extension_unchecked(extension)
        };

        let audio = Audio::new(
            audio_format_family,
            file_meta.clone(),
            hash,
            tag_meta
        );

        let mutable_audio_snapshot = audio.mutable.lock().unwrap().clone();

        audio
            .to_snapshot(mutable_audio_snapshot)
            .persist(&context.cache_dir)?;

        let audio = Arc::new(audio);

        self.audio.push(Arc::clone(&audio));

        let audio_view = AudioView::new(audio, file_meta);

        Ok(audio_view)
    }

    pub fn get_or_create_image_view(
        &mut self,
        context: &Context,
        source_path: &Path
    ) -> ImageView {
        let file_meta = FileMeta::new(context, source_path);

        for image in &self.images {
            if image.revive_view(&file_meta) {
                return ImageView::new(file_meta, image.clone());
            }
        }

        let hash = SourceHash::new(&context.site_dir.join(source_path));

        for image in &self.images {
            if image.hash == hash {
                image.add_view(&file_meta);
                return ImageView::new(file_meta, image.clone());
            }
        }

        let image = Arc::new(Image::new(file_meta.clone(), hash));

        self.images.push(Arc::clone(&image));

        ImageView::new(file_meta, image)
    }

    /// This basically checks "Do we have a cached procedural cover with the
    /// hash signature that uniquely identifies the procedural cover?"
    pub fn get_or_create_procedural_cover<R: Reporter>(
        &mut self,
        context: &Context,
        cover_generator: CoverGenerator,
        processing: &Processing<R>,
        title: &str,
        tracks: &[&Track]
    ) -> Result<Arc<ProceduralCover>, PreprocessingError> {
        // Compute a signature for the needed cover, factoring in all data
        // that is used in the generation of the cover (cover generator and
        // tracks).
        let mut hasher = DefaultHasher::new();

        cover_generator.hash(&mut hasher);

        for track in tracks {
            if let Some(audio_view) = &track.audio_view {
                audio_view.hash.hash(&mut hasher);
            }
        }

        let signature = hasher.finish();

        // If we already have a cached procedural cover matching the signature, return it

        for procedural_cover in &self.procedural_covers {
            if procedural_cover.signature == signature {
                procedural_cover.mutable.lock().unwrap().unmark_stale();
                return Ok(procedural_cover.clone());
            }
        }

        // Otherwise generate the cover, persist it to cache and return it

        processing.cancellation_checkpoint::<PreprocessingError>()?;

        let procedural_cover_mutable = cover_generator.generate(
            context,
            processing,
            signature,
            title,
            tracks
        );

        let procedural_cover_mutable_snapshot = procedural_cover_mutable.clone();

        let procedural_cover = Arc::new(ProceduralCover::new(procedural_cover_mutable, signature));

        procedural_cover
            .to_snapshot(procedural_cover_mutable_snapshot)
            .persist(&context.cache_dir)?;

        self.procedural_covers.push(Arc::clone(&procedural_cover));

        Ok(procedural_cover)
    }
}

impl CacheOptimization {
    pub fn from_key(key: &str) -> Option<CacheOptimization> {
        match key {
            "delayed" => Some(CacheOptimization::Delayed),
            "immediate" => Some(CacheOptimization::Immediate),
            "manual" => Some(CacheOptimization::Manual),
            "wipe" => Some(CacheOptimization::Wipe),
            _ => None
        }
    }
}

impl std::fmt::Display for CacheOptimization {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let text = match self {
            CacheOptimization::Default => "Default",
            CacheOptimization::Delayed => "Delayed",
            CacheOptimization::Immediate => "Immediate",
            CacheOptimization::Manual => "Manual",
            CacheOptimization::Wipe => "Wipe"
        };

        write!(f, "{}", text)
    }
}

impl CacheOptimizer {
    pub fn new(
        invocation_time: DateTime<Utc>,
        optimization: CacheOptimization
    ) -> CacheOptimizer {
        CacheOptimizer {
            invocation_time,
            optimization
        }
    }

    /// Gets passed the `marked_stale` option of some asset-like entity ([Asset],
    /// [ArtistAssets], [CoverAssets], [ProceduralCoverAssets]) and based on the
    /// passed cache optimization and build begin time decides whether that
    /// entity can be considered obsolete (i.e.: removable).
    pub fn obsolete(&self, optimizable: impl ReadStale) -> bool {
        match optimizable.marked_stale() {
            Some(marked_stale) => {
                match self.optimization {
                    CacheOptimization::Default |
                    CacheOptimization::Delayed => {
                        self.invocation_time.signed_duration_since(*marked_stale) > Duration::hours(24)
                    }
                    CacheOptimization::Immediate |
                    CacheOptimization::Wipe => true,
                    CacheOptimization::Manual => false
                }
            },
            None => false
        }
    }
}

impl<T: MutateStale> MutateStale for &mut T {
    fn mark_stale(&mut self, invocation_time: DateTime<Utc>) {
        (**self).mark_stale(invocation_time);
    }

    fn unmark_stale(&mut self) {
        (**self).unmark_stale();
    }
}

impl<T: ReadStale> ReadStale for &T {
    fn marked_stale(&self) -> &Option<DateTime<Utc>> {
        (**self).marked_stale()
    }

    fn is_stale(&self) -> bool {
        (**self).is_stale()
    }
}

impl View {
    /// Check whether the file path in the view still exists and the file's
    /// metadata still 1:1 matches what is stored in the view.
    pub fn exists(&self, context: &Context) -> bool {
        if context.site_dir.join(&self.file_meta.path).exists() {
            let file_meta_now = FileMeta::new(context, &self.file_meta.path);

            if file_meta_now == self.file_meta {
                return true;
            }
        }

        false
    }

    pub fn new(file_meta: FileMeta) -> View {
        View {
            file_meta,
            marked_stale: None
        }
    }
}

impl MutateStale for View {
    fn mark_stale(&mut self, invocation_time: DateTime<Utc>) {
        if self.marked_stale.is_none() {
            self.marked_stale = Some(invocation_time);
        }
    }

    fn unmark_stale(&mut self) {
        self.marked_stale = None;
    }
}

impl ReadStale for &View {
    fn marked_stale(&self) -> &Option<DateTime<Utc>> {
        &self.marked_stale
    }

    fn is_stale(&self) -> bool {
        self.marked_stale.is_some()
    }
}
