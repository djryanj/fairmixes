// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use serde_derive::{Serialize, Deserialize};

use faircamp_util::ffs;
use faircamp_util::{generic_hash, url_safe_base64};

use crate::{
    Asset,
    AssetIntent,
    AudioFormat,
    AudioFormatFamily,
    AudioMeta,
    CacheOptimizer,
    Context,
    FileMeta,
    MutateStale,
    PreprocessingError,
    Processing,
    ProcessingMessageCategory,
    ReadStale,
    Reporter,
    SourceHash,
    TagMapping,
    TagMeta,
    View
};
use crate::ffmpeg;
use crate::util::uid;

mod proc_audio;

pub use proc_audio::{ProcAudio, ProcAudioAsset, ProcAudioFormat};

#[derive(Debug, Deserialize, Serialize)]
pub struct Audio {
    pub format_family: AudioFormatFamily,
    pub hash: SourceHash,
    pub mutable: Mutex<AudioMutable>,
    /// Tag metadata is always fetched when we initialize audio
    /// (unlike audio metadata and peaks, which we compute lazily).
    pub tag_meta: TagMeta
}

/// Holds the retrieved audio metadata (audio_meta), tag_metadata
/// (tag_meta) and other datapoints of a uniquely identified (hash) audio
/// source file and all its available processed versions.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AudioMutable {
    pub meta: Option<AudioMeta>,
    /// A simplified, compressed sequence of peaks computed from the audio,
    /// which are used to compute waveform visualizations. Each peak is a u8
    /// in the range from 0 ("silence") to 255 (maximum amplitude).
    pub peaks: Option<Vec<u8>>,
    /// Alternate, processed versions of this audio (e.g. transcoded to a
    /// different format or just rewritten with different tags)
    pub processed: Vec<ProcessedAudio>,
    pub views: Vec<View>
}

#[derive(Clone, Debug)]
pub struct AudioView {
    audio: Arc<Audio>,
    pub file_meta: FileMeta
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AudioSnapshot {
    pub format_family: AudioFormatFamily,
    pub hash: SourceHash,
    pub mutable: AudioMutable,
    pub tag_meta: TagMeta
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
    pub fn add_view(&self, file_meta: &FileMeta) {
        let view = View::new(file_meta.clone());
        self.mutable.lock().unwrap().views.push(view);
    }

    pub fn mark_all_stale(&self, timestamp: DateTime<Utc>) {
        let mut audio_mutable = self.mutable.lock().unwrap();

        for processed_audio in audio_mutable.processed.iter_mut() {
            processed_audio.asset.mark_stale(timestamp);
        }

        for view in audio_mutable.views.iter_mut() {
            view.mark_stale(timestamp);
        }
    }

    pub fn new(
        audio_format_family: AudioFormatFamily,
        file_meta: FileMeta,
        hash: SourceHash,
        tag_meta: TagMeta
    ) -> Audio {
        let mutable = Mutex::new(AudioMutable::new(file_meta));

        Audio {
            format_family: audio_format_family,
            hash,
            mutable,
            tag_meta
        }
    }

    /// If all of the [Audio] was optimized away (i.e. deleted), this returns
    /// Ok(true) to indicate that it can/should be removed from the cache
    pub fn optimize<R: Reporter>(
        &self,
        cache_dir: &Path,
        optimizer: &CacheOptimizer,
        processing: &Processing<R>
    ) -> Result<bool, ffs::Error> {
        let mut audio_mutable = self.mutable.lock().unwrap();

        audio_mutable.views.retain(|view| {
            if optimizer.obsolete(view) {
                let path_display = view.file_meta.path.display();
                let message = format!("Removed expired cache view for {path_display}.");

                processing.report(ProcessingMessageCategory::Cache, message);

                false
            } else {
                true
            }
        });

        if audio_mutable.processed
            .iter()
            .any(|processed_audio| optimizer.obsolete(&processed_audio.asset))
        {
             let views_context = if audio_mutable.views.is_empty() {
                "without views".to_string()
            } else {
                let paths = audio_mutable.views
                    .iter()
                    .map(|view| view.file_meta.path.display().to_string())
                    .collect::<Vec<String>>()
                    .join(", ");

                format!("for {paths}")
            };

            let removed_processed_audio = audio_mutable.processed
                .extract_if(.., |processed_audio| optimizer.obsolete(&processed_audio.asset))
                .collect::<Vec<ProcessedAudio>>();

            for processed_audio in removed_processed_audio {
                ffs::remove_file(cache_dir.join(&processed_audio.asset.filename))?;

                let format = processed_audio.format;
                let message = format!("Removed cached processed audio ({format}) {views_context}.");
                processing.report(ProcessingMessageCategory::Cache, message);
            }
        }

        if audio_mutable.processed.is_empty() && audio_mutable.views.is_empty() {
            let snapshot_filename = AudioSnapshot::filename(&self.hash);
            let snapshot_path = cache_dir.join(snapshot_filename);

            ffs::remove_file(snapshot_path)?;

            Ok(true)
        } else {
            self.to_snapshot(audio_mutable.clone()).persist(cache_dir)?;

            Ok(false)
        }
    }

    pub fn report_stale(
        &self,
        num_unused: &mut u32,
        unused_bytesize: &mut u64
    ) {
        let audio_mutable = self.mutable.lock().unwrap();

        for processed in &audio_mutable.processed {
            if processed.asset.is_stale() {
                *num_unused += 1;
                *unused_bytesize += processed.asset.filesize_bytes;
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

    pub fn to_snapshot(&self, audio_mutable: AudioMutable) -> AudioSnapshot {
        AudioSnapshot::new(self, audio_mutable)
    }
}

impl AudioMutable {
    pub fn new(file_meta: FileMeta) -> AudioMutable {
        let views = vec![View::new(file_meta)];

        AudioMutable {
            meta: None,
            peaks: None,
            processed: Vec::new(),
            views
        }
    }
}

impl AudioSnapshot {
    /// Increase version on each change to the data layout of [Audio] (or of
    /// underlying structs that are contained within, or their computation).
    /// This automatically informs the cache not to try to deserialize
    /// manifests that hold old, incompatible data.
    pub const EXTENSION: &'static str = ".audio2";

    pub fn deserialize(path: &Path) -> Option<AudioSnapshot> {
        match fs::read(path) {
            Ok(bytes) => bincode::deserialize::<AudioSnapshot>(&bytes).ok(),
            Err(_) => None
        }
    }

    pub fn filename(hash: &SourceHash) -> String {
        let extension = AudioSnapshot::EXTENSION;
        let hash = url_safe_base64(hash.value);

        format!("{hash}{extension}")
    }

    pub fn into_audio(self) -> Audio {
        Audio {
            format_family: self.format_family,
            hash: self.hash,
            mutable: Mutex::new(self.mutable),
            tag_meta: self.tag_meta
        }
    }

    pub fn new(
        audio: &Audio,
        mutable: AudioMutable
    ) -> AudioSnapshot {
        let format_family = audio.format_family;
        let hash = audio.hash.clone();
        let tag_meta = audio.tag_meta.clone();

        AudioSnapshot {
            format_family,
            hash,
            mutable,
            tag_meta
        }
    }

    pub fn persist(&self, cache_dir: &Path) -> Result<(), ffs::Error> {
        let filename = AudioSnapshot::filename(&self.hash);
        let serialized = bincode::serialize(self).unwrap();

        ffs::write(cache_dir.join(filename), serialized)
    }
}

impl AudioView {
    /// Returns the extension without the leading dot, for instance "mp3"
    /// or "wav"
    ///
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

    pub fn new(
        audio: Arc<Audio>,
        file_meta: FileMeta
    ) -> AudioView {
        AudioView {
            audio,
            file_meta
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
    ) -> Result<(PathBuf, u64), PreprocessingError> {
        if audio_format.requires_processing() || tag_mapping.requires_processing() {
            let tag_signature = generic_hash(tag_mapping);

            // First, attempt to return already available, precomputed material

            {
                let mut audio_mutable = self.audio.mutable.lock().unwrap();

                if let Some(processed_audio) = audio_mutable.processed
                    .iter_mut()
                    .find(|processed_audio|
                        processed_audio.format == audio_format &&
                        processed_audio.tag_signature == tag_signature
                    )
                {
                    let asset = &mut processed_audio.asset;

                    let path = context.cache_dir.join(&asset.filename);
                    let size = asset.filesize_bytes;

                    if asset_intent == AssetIntent::Deliverable {
                        asset.unmark_stale();

                        self.audio
                            .to_snapshot(audio_mutable.clone())
                            .persist(&context.cache_dir)?;
                    }

                    return Ok((path, size));
                }
            }

            // Second, when necessary, compute the requested material

            processing.cancellation_checkpoint::<PreprocessingError>()?;

            let target_extension = audio_format.extension(self);
            let target_filestem = uid();
            let target_filename = format!("{target_filestem}.{target_extension}");

            let audio_file_path_display = self.file_meta.path.display();
            let message = format!("{audio_file_path_display} ({audio_format}, {tag_mapping})");
            processing.report(ProcessingMessageCategory::AudioProcessing, message);

            ffmpeg::process(
                cover_path,
                context.ffmpeg.as_ref().unwrap(),
                &context.site_dir.join(&self.file_meta.path),
                &context.cache_dir.join(&target_filename),
                self.audio.format_family,
                tag_mapping,
                audio_format
            ).unwrap();

            let asset = Asset::new(
                asset_intent,
                build_invocation_time,
                context,
                target_filename
            );

            let path = context.cache_dir.join(&asset.filename);
            let size = asset.filesize_bytes;

            let processed_audio = ProcessedAudio::new(
                asset,
                audio_format,
                tag_signature
            );

            {
                let mut audio_mutable = self.audio.mutable.lock().unwrap();

                audio_mutable.processed.push(processed_audio);

                self.audio
                    .to_snapshot(audio_mutable.clone())
                    .persist(&context.cache_dir)?;
            }

            Ok((path, size))
        } else {
            let path = context.site_dir.join(&self.file_meta.path);
            let size = self.file_meta.size;

            Ok((path, size))
        }
    }
}

impl Deref for AudioView {
    type Target = Audio;

    fn deref(&self) -> &Audio {
        &self.audio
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
