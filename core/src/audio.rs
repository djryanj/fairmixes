// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cell::{Ref, RefCell, RefMut};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use chrono::{DateTime, Utc};
use serde_derive::{Serialize, Deserialize};

use faircamp_util::{generic_hash, url_safe_base64};

use crate::{
    Asset,
    AssetIntent,
    AudioFormat,
    AudioFormatFamily,
    AudioMeta,
    Context,
    FileMeta,
    MutateStale,
    Processing,
    ProcessingMessageCategory,
    Reporter,
    SourceHash,
    TagMapping,
    TagMeta,
    View
};
use crate::ffmpeg;
use crate::util::uid;

/// Holds the retrieved audio metadata (audio_meta), tag_metadata
/// (tag_meta) and other datapoints of a uniquely identified (hash) audio
/// source file and all its available processed versions.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Audio {
    pub format_family: AudioFormatFamily,
    pub hash: SourceHash,
    pub meta: Option<AudioMeta>,
    /// A simplified, compressed sequence of peaks computed from the audio,
    /// which are used to compute waveform visualizations. Each peak is a u8
    /// in the range from 0 ("silence") to 255 (maximum amplitude).
    pub peaks: Option<Vec<u8>>,
    /// Alternate, processed versions of this audio (e.g. transcoded to a
    /// different format or just rewritten with different tags)
    pub processed: Vec<ProcessedAudio>,
    /// Tag metadata is always fetched when we initialize audio
    /// (unlike audio metadata and peaks, which we compute lazily).
    pub tag_meta: TagMeta,
    pub views: Vec<View>
}

#[derive(Clone, Debug)]
pub struct AudioRc {
    audio: Rc<RefCell<Audio>>,
}

#[derive(Clone, Debug)]
pub struct AudioRcView {
    audio: AudioRc,
    pub file_meta: FileMeta
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProcessedAudio {
    pub asset: Asset,
    pub format: AudioFormat,
    /// This is a hash computed from TagMapping, allowing us to retrieve the
    /// right processed audio without cloning an entire tag mapping struct to
    /// each processed audio in the cache.
    pub tag_signature: u64
}

impl Audio {
    /// Increase version on each change to the data layout of [Audio]
    /// (or underlying structs that are contained within). This automatically
    /// informs the cache not to try to deserialize manifests that hold old,
    /// incompatible data.
    pub const CACHE_SERIALIZATION_KEY: &'static str = "audio1";

    pub fn deserialize_cached(path: &Path) -> Option<Audio> {
        match fs::read(path) {
            Ok(bytes) => bincode::deserialize::<Audio>(&bytes).ok(),
            Err(_) => None
        }
    }

    /// Only call this if you know the format must exist (e.g. right after requesting
    /// it through [process]), because it will panic if it doesn't.
    pub fn get_processed_unchecked(
        &self,
        format: AudioFormat,
        tag_signature: u64
    ) -> &ProcessedAudio {
        self.processed
            .iter()
            .find(|processed_audio|
                processed_audio.format == format &&
                processed_audio.tag_signature == tag_signature
            )
            .unwrap()
    }

    // TODO: Introduce a SomethingHash struct that holds an additional version
    // identifer just like we do with SourceHash? (needs to happen all over
    // the place)
    fn get_processed_mut(
        &mut self,
        format: AudioFormat,
        tag_signature: u64
    ) -> Option<&mut Asset> {
        self.processed
            .iter_mut()
            .find(|processed_audio|
                processed_audio.format == format &&
                processed_audio.tag_signature == tag_signature
            )
            .map(|processed_audio| &mut processed_audio.asset)
    }

    pub fn manifest_path(&self, cache_dir: &Path) -> PathBuf {
        let hash = url_safe_base64(self.hash.value);
        let key = Audio::CACHE_SERIALIZATION_KEY;

        let manifest_filename = format!("{hash}.{key}.bincode");

        cache_dir.join(manifest_filename)
    }

    pub fn mark_all_stale(&mut self, timestamp: DateTime<Utc>) {
        for processed_audio in self.processed.iter_mut() {
            processed_audio.asset.mark_stale(timestamp);
        }

        for view in self.views.iter_mut() {
            view.mark_stale(timestamp);
        }
    }

    pub fn new(
        audio_format_family: AudioFormatFamily,
        file_meta: FileMeta,
        hash: SourceHash,
        tag_meta: TagMeta
    ) -> Audio {

        Audio {
            format_family: audio_format_family,
            hash,
            meta: None,
            peaks: None,
            processed: Vec::new(),
            tag_meta,
            views: vec![View::new(file_meta)]
        }
    }

    pub fn persist_to_cache(&self, cache_dir: &Path) {
        let serialized = bincode::serialize(self).unwrap();
        fs::write(self.manifest_path(cache_dir), serialized).unwrap();
    }
}

impl AudioRc {
    pub fn add_view(&self, file_meta: &FileMeta) {
        self.audio.borrow_mut().views.push(View::new(file_meta.clone()));
    }

    pub fn borrow(&self) -> Ref<'_, Audio> {
        self.audio.borrow()
    }

    pub fn borrow_mut(&self) -> RefMut<'_, Audio> {
        self.audio.borrow_mut()
    }

    pub fn matches_hash(&self, hash: &SourceHash) -> bool {
        self.audio.borrow().hash == *hash
    }

    pub fn new(audio: Audio) -> AudioRc {
        AudioRc {
            audio: Rc::new(RefCell::new(audio))
        }
    }

    pub fn revive_view(&self, file_meta: &FileMeta) -> bool {
        for view_mut in self.audio.borrow_mut().views.iter_mut() {
            if view_mut.file_meta == *file_meta {
                view_mut.unmark_stale();
                return true;
            }
        }

        false
    }
}

impl AudioRcView {
    pub fn borrow(&self) -> Ref<'_, Audio> {
        self.audio.borrow()
    }

    pub fn borrow_mut(&self) -> RefMut<'_, Audio> {
        self.audio.borrow_mut()
    }

    /// This implementation relies on two assumptions:
    /// 1. Our source audio files always have an extension (we don't ever
    /// register audio files without extension)
    /// 2. The extension on the source audio file is valid UTF-8 (as we match
    /// against known extensions before registering this should always hold
    /// true as well)
    pub fn extension(&self) -> &str {
        self.file_meta.path
            .extension()
            .unwrap()
            .to_str()
            .unwrap()
    }

    pub fn new(file_meta: FileMeta, audio: AudioRc) -> AudioRcView {
        AudioRcView {
            file_meta,
            audio
        }
    }

    /// This determines and if necessary performs all processing required to
    /// obtain an asset for the audio in the requested audio format and with
    /// the requested tag mapping. It then returns a tuple of `(path, size)`.
    /// If the cache already has a fitting processed asset, or no processing
    /// is required at all (= the original file happens to be the requested
    /// asset) the requested asset is instantly returned without any
    /// intermediate processing.
    pub fn procure_asset<R: Reporter>(
        &self,
        asset_intent: AssetIntent,
        audio_format: AudioFormat,
        build_invocation_time: DateTime<Utc>,
        context: &Context,
        cover_path: Option<&PathBuf>,
        processing: &Processing<R>,
        tag_mapping: &TagMapping
    ) -> (PathBuf, u64) {
        let mut audio_mut = self.audio.borrow_mut();

        if audio_format.requires_processing() || tag_mapping.requires_processing() {
            let tag_signature = generic_hash(tag_mapping);

            let path;
            let size;

            if let Some(asset) = audio_mut.get_processed_mut(audio_format, tag_signature) {
                path = context.cache_dir.join(&asset.filename);
                size = asset.filesize_bytes;

                if asset_intent == AssetIntent::Deliverable {
                    asset.unmark_stale();
                    audio_mut.persist_to_cache(&context.cache_dir);
                }
            } else {
                let target_extension = audio_format.extension(self);
                let target_filestem = uid();
                let target_filename = format!("{target_filestem}.{target_extension}");

                let audio_file_path_display = self.file_meta.path.display();
                let message = format!("{audio_file_path_display} ({audio_format}, {tag_mapping})");
                processing.reporter.report(ProcessingMessageCategory::AudioProcessing, message);

                ffmpeg::process(
                    cover_path,
                    &context.catalog_dir.join(&self.file_meta.path),
                    &context.cache_dir.join(&target_filename),
                    audio_mut.format_family,
                    tag_mapping,
                    audio_format
                ).unwrap();

                let asset = Asset::new(
                    asset_intent,
                    build_invocation_time,
                    context,
                    target_filename
                );

                path = context.cache_dir.join(&asset.filename);
                size = asset.filesize_bytes;

                let processed_audio = ProcessedAudio::new(
                    asset,
                    audio_format,
                    tag_signature
                );

                audio_mut.processed.push(processed_audio);
                audio_mut.persist_to_cache(&context.cache_dir);
            }

            (path, size)
        } else {
            let path = context.catalog_dir.join(&self.file_meta.path);
            let size = self.file_meta.size;

            (path, size)
        }
    }
}

impl ProcessedAudio {
    pub fn new(
        asset: Asset,
        format: AudioFormat,
        tag_signature: u64
    ) -> ProcessedAudio {
        ProcessedAudio {
            asset,
            format,
            tag_signature
        }
    }
}
