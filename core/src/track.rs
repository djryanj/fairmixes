// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::io;
use std::sync::{Arc, Mutex};

use log::info;

use crate::{
    AudioView,
    Cache,
    Catalog,
    Context,
    DescribedImage,
    DownloadAccess,
    DownloadFormat,
    Extra,
    FairDir,
    FileMeta,
    HeuristicFilenameMeta,
    IdleSubdir,
    ImageView,
    Link,
    Permalink,
    Price,
    Processing,
    Propagation,
    PropagatingIn,
    Release,
    Reporter,
    SourceDir,
    StreamingQuality,
    TagAgenda,
    ThemePropagatingIn,
    TrackNumbering,
    UpdateError
};

use crate::manifest::read_track_manifest;
use crate::pick_best_cover_image;

#[derive(Clone, Debug)]
pub struct Track {
    /// Names/aliases that should be mapped to this track, as specified as an
    /// override in the manifest
    pub artists_from_manifest: Vec<String>,
    /// A cache-backed handle on the actual audio file, which might be None if
    /// it's a track without audio file (e.g. an in progress or track preview
    /// page)
    pub audio_view: Option<AudioView>,
    pub copy_link: PropagatingIn<bool>,
    pub cover: Option<DescribedImage>,
    pub dir_errors: Vec<String>,
    pub dirs: Vec<IdleSubdir>,
    pub download_access: PropagatingIn<DownloadAccess>,
    pub download_codes: PropagatingIn<Vec<String>>,
    pub download_formats: PropagatingIn<Vec<DownloadFormat>>,
    pub embedding: PropagatingIn<bool>,
    pub extra_downloads: PropagatingIn<bool>,
    pub extras: Vec<Extra>,
    pub extras_label: Option<String>,
    // TODO: Re-check if we need this post-creation (if not we don't need to store it on Track)
    pub heuristic_filename_meta: Option<HeuristicFilenameMeta>,
    pub index_page: bool,
    pub links: Vec<Link>,
    pub manifest_errors: Vec<String>,
    pub more: Option<String>,
    /// Optional custom label for the button that (by default) says "More" on the
    /// track page and points to additional long-form content for the track.
    /// For tracks this label is also displayed in the track list on a release page.
    pub more_label: PropagatingIn<Option<String>>,
    pub offline: bool,
    pub payment_info: PropagatingIn<Option<String>>,
    pub permalink: Option<Permalink>,
    pub podcast_explicit: PropagatingIn<Option<bool>>,
    pub price: PropagatingIn<Price>,
    /// Relative path of the track (or release) directory in the catalog
    /// directory (for instance used to augment permalink conflict errors with
    /// additional info for resolving the conflict).
    pub source_dir: SourceDir,
    /// Whether players should offer speed controls for this track
    pub speed_controls: PropagatingIn<bool>,
    pub streaming_quality: PropagatingIn<StreamingQuality>,
    pub synopsis: Option<String>,
    /// Describes if/how audio file tags (metadata) should be written to the
    /// processed audio assets (e.g. copying original tags, removing all tags,
    /// or some other specified behavior).
    pub tag_agenda: PropagatingIn<TagAgenda>,
    pub theme: ThemePropagatingIn,
    /// An explicit title coming from the manifest, but this can also be
    /// missing and instead be given by audio file metadata, or the audio
    /// file name itself (either as heuristic audio meta or taking the raw
    /// file name).
    pub title_from_manifest: Option<String>,
    pub track_numbering: PropagatingIn<TrackNumbering>,
    pub track_number_from_manifest: Option<u32>,
    pub unlisted: bool,
    pub unlock_info: PropagatingIn<Option<String>>
}

impl Track {
    /// Returns the artists for this track, factoring in false aliases
    /// specified for artists at the catalog level.
    pub fn artists(&self, catalog: &Catalog) -> Vec<String> {
        // If the artists were overridden in the manifest,
        // use this as first choice
        if !self.artists_from_manifest.is_empty() {
            return self.artists_from_manifest.clone();
        }

        // If an audio file is available, use the artist tag(s) from it as
        // second choice
        if let Some(audio_view) = &self.audio_view {
            let artists_from_tags = audio_view.tag_meta.artists();

            let mut artists_from_tags_dealiased = Vec::new();

            for artist_from_tag in artists_from_tags {
                let mut replace = false;

                for artist in &catalog.artists_ref() {
                    for false_alias in &artist.false_aliases {
                        if artist_from_tag == false_alias {
                            artists_from_tags_dealiased.push(artist.name().to_string());
                            replace = true;
                        }
                    }
                }

                if !replace {
                    artists_from_tags_dealiased.push(artist_from_tag.to_string());
                }
            }

            return artists_from_tags_dealiased;
        }

        Vec::new()
    }

    pub fn dir_name(&self) -> &str {
        self.source_dir.last_component_unchecked()
    }

    pub fn new(
        propagation: Propagation,
        source_dir: SourceDir
    ) -> Track {
        Track {
            artists_from_manifest: Vec::new(),
            audio_view: None,
            copy_link: propagation.copy_link.into(),
            cover: None,
            dir_errors: Vec::new(),
            dirs: Vec::new(),
            download_access: propagation.track_download_access.into(),
            download_codes: propagation.download_codes.into(),
            download_formats: propagation.track_download_formats.into(),
            embedding: propagation.embedding.into(),
            extra_downloads: propagation.track_extra_downloads.into(),
            extras: Vec::new(),
            extras_label: None,
            heuristic_filename_meta: None,
            index_page: false,
            links: Vec::new(),
            manifest_errors: Vec::new(),
            more: None,
            more_label: propagation.more_label.into(),
            offline: false,
            payment_info: propagation.payment_info.into(),
            permalink: None,
            podcast_explicit: propagation.podcast.explicit.into(),
            price: propagation.track_price.into(),
            source_dir,
            speed_controls: propagation.speed_controls.into(),
            streaming_quality: propagation.streaming_quality.into(),
            synopsis: None,
            tag_agenda: propagation.tag_agenda.into(),
            title_from_manifest: None,
            track_number_from_manifest: None,
            track_numbering: propagation.track_numbering.into(),
            theme: propagation.theme.into(),
            unlisted: false,
            unlock_info: propagation.unlock_info.into()
        }
    }

    /// Returns either the manually specified permalink from the manifest, or
    /// a permalink dynamically generated from the track title and, if
    /// available, release permalink (the latter serving to greatly decrease
    /// the potential for conflicts in generated permalinks).
    pub fn permalink(&self, release: Option<&Release>) -> Permalink {
        match &self.permalink {
            Some(permalink) => permalink.clone(),
            None => {
                let track_permalink = Permalink::generate(&self.title());

                match release {
                    Some(release) => release.permalink().extend(track_permalink),
                    None => track_permalink
                }
            }
        }
    }

    pub fn read_track_dir<R: Reporter>(
        cache: &Mutex<Cache>,
        context: &Context,
        fair_dir: FairDir,
        processing: &Processing<R>,
        propagation: Propagation
    ) -> Result<Arc<Track>, io::Error> {
        let source_dir = fair_dir.source_dir(context);

        let mut track = Track::new(propagation, source_dir.clone());

        if let Some(track_manifest) = &fair_dir.track_manifest {
            info!("Reading track manifest {}", track_manifest.display());

            read_track_manifest(
                cache,
                context,
                &fair_dir.path,
                track_manifest,
                &mut track
            );
        }

        if fair_dir.audio_files.len() > 1 {
            let track_dir = source_dir.filesystem_relative();
            let error = format!("Encountered multiple audio files in track directory '{track_dir}', but only one can be provided");

            track.dir_errors.push(error);
        } else if let Some(audio_path) = fair_dir.audio_files.first() {
            let extension = audio_path
                .extension()
                .unwrap()
                .to_str()
                .unwrap()
                .to_lowercase()
                .as_str()
                .to_string();

            let path_relative_to_catalog = audio_path.strip_prefix(&context.catalog_dir).unwrap();

            info!("Reading track {}", path_relative_to_catalog.display());

            let audio_view = cache.lock().unwrap().get_or_create_audio_view(
                context,
                &extension,
                processing,
                path_relative_to_catalog
            )?;

            if let Some(err) = audio_view.tag_meta.error() {
                let path_display = path_relative_to_catalog.display();
                let error = format!("Encountered a tag extraction error for track '{path_display}' ({err})");

                track.dir_errors.push(error);
            }

            for download_format in track.download_formats.resolved() {
                if download_format.is_lossless(audio_view.format_family) &&
                    !audio_view.format_family.is_lossless()
                {
                    let path_display = audio_view.file_meta.path.display();
                    let error = format!("Track {path_display} comes from a lossy source format, offering it in a lossless download format is somewhat wasteful and misleading to those who will download it.");
                    track.dir_errors.push(error);
                }
            }

            track.audio_view = Some(audio_view);

        }

        // Process bare image paths into ImageRc representations
        let images: Vec<ImageView> = fair_dir.image_files
            .into_iter()
            .map(|image_path| {
                let path_relative_to_catalog = image_path.strip_prefix(&context.catalog_dir).unwrap();

                // TODO: Here and elsewhere reconsider if we *really* need
                // these log entries at all. These are very basic procedures
                // in the whole process and logging at these points has been
                // needed next to never (and can still be added on specific
                // ocassions).
                info!("Reading image {}", path_relative_to_catalog.display());

                cache.lock().unwrap().get_or_create_image(context, path_relative_to_catalog)
            })
            .collect();

        if track.cover.is_none() && !images.is_empty() {
            track.cover = pick_best_cover_image(&images);
        }

        // TODO: This warning needs to happen elsewhere (build time/ui etc.)
        // if cover.as_ref().is_some_and(|described_image| described_image.description.is_none()) {
        //     warn_discouraged!("The cover image for track '{}' is missing an image description.", title);
        // }

        let mut extras = Vec::new();
        for image in images {
            if let Some(described_image) = &track.cover {
                // If the image we're iterating is the cover image for this release
                // we don't include it as an extra (as it would be redundant).
                if image.file_meta.path == described_image.file_meta.path {
                    continue
                }
            }

            let extra = Extra::new(image.file_meta.clone());
            extras.push(extra);
        }

        for extra_path in fair_dir.extra_files {
            let path_relative_to_catalog = extra_path.strip_prefix(&context.catalog_dir).unwrap();
            let file_meta = FileMeta::new(context, path_relative_to_catalog);
            extras.push(Extra::new(file_meta));
        }

        for dir_path in &fair_dir.dirs {
            let idle_subdir = IdleSubdir::read(
                context,
                dir_path,
                processing
            )?;

            track.dirs.push(idle_subdir);
        }

        Ok(Arc::new(track))
    }

    pub fn title(&self) -> String {
        match &self.title_from_manifest {
            Some(title) => title.clone(),
            None => {
                if let Some(title_from_tag) = self.audio_view
                    .as_ref()
                    .and_then(|audio_view| {
                        audio_view.tag_meta.title().clone()
                    })
                {
                    // Take the title from tag meta (first choice)
                    title_from_tag
                } else if let Some(heuristic_filename_meta) = &self.heuristic_filename_meta {
                    // Take the title from heuristic filename meta (second choice)
                    heuristic_filename_meta.title.clone()
                } else if let Some(audio_view) = &self.audio_view {
                    // Take the audio file name as title (third choice)
                    audio_view.file_meta.path
                        .file_stem()
                        .unwrap()
                        .to_str()
                        .unwrap()
                        .to_string()
                } else {
                    // Take the track directory name as title (fourth choice).
                    // Note that a track's source directory can also be a
                    // release directory, but in that case an audio file must
                    // exist, and then we'd never enter in this branch
                    // because the audio file name is picked first.
                    self.source_dir.last_component_unchecked().to_string()
                }
            }
        }
    }

    /// Returns the track number by checking in three different places in
    /// order (manifest, audio file tags, audio filename).
    pub fn track_number(&self) -> Option<u32> {
        // If the manifest specifies/overrides the track number, use that first
        if let Some(track_number_from_manifest) = self.track_number_from_manifest {
            return Some(track_number_from_manifest);
        }

        // If the tags specify a track number, use that as second choice
        if let Some(audio_view) = &self.audio_view {
            if let Some(track_number_from_tags) = audio_view.tag_meta.track_number() {
                return Some(*track_number_from_tags);
            }
        }

        // If the filename contains a heuristically determined track number, use that as third choice
        if let Some(heuristic_filename_meta) = &self.heuristic_filename_meta {
            return Some(heuristic_filename_meta.track_number);
        }

        None
    }

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        context: &Context,
        processing: &Processing<R>,
        source_dir: &SourceDir
    )-> Result<(), io::Error> {
        if source_dir.is_direct_descendant_of(&self.source_dir) {
            // Add/replace a direct descendant of the track dir

            let path = context.catalog_dir.join(source_dir.filesystem_relative());

            let idle_subdir_new = IdleSubdir::read(
                context,
                &path,
                processing
            )?;

            if let Some(idle_subdir) = self.dirs
                .iter_mut()
                .find(|idle_subdir| idle_subdir.source_dir() == source_dir)
            {
                *idle_subdir = idle_subdir_new;
            } else {
                self.dirs.push(idle_subdir_new);
            }
        } else {
            // Update a deeper descendant of the track dir

            if let Some(idle_subdir) = self.dirs
                .iter_mut()
                .find(|dir| source_dir.starts_with(dir.source_dir()))
            {
                idle_subdir.update_descendant_from_filesystem(
                    context,
                    processing,
                    source_dir
                );
            }
        }

        Ok(())
    }

    pub fn write_manifest(&self, context: &Context) -> Result<(), UpdateError> {
        if !self.manifest_errors.is_empty() {
            return Err(UpdateError::InvalidManifest);
        }

        let mut eno = String::new();

        if self.offline {
            eno.push_str("offline\n");
        }

        if let Some(title) = &self.title_from_manifest {
            eno.push_str(&format!("title: {title}\n"));
        }

        if self.unlisted {
            eno.push_str("unlisted\n");
        }

        // TODO: Add other fields

        let manifest_path = context.catalog_dir
            .join(self.source_dir.filesystem_relative())
            .join("track.eno");

        fs::write(manifest_path, eno)?;

        Ok(())
    }
}
