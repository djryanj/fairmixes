// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::sync::{Arc, Mutex};

use chrono::NaiveDate;
use log::info;
use sanitize_filename::sanitize;

use crate::{
    Archives,
    Cache,
    Catalog,
    Context,
    DescribedImage,
    DownloadAccess,
    DownloadFormat,
    ExtraDownloads,
    FairDir,
    Feeds,
    FileMeta,
    ImageView,
    Link,
    NonPropagatingInOut,
    Origin,
    Permalink,
    PodcastPropagatingInOut,
    Price,
    Processing,
    Propagation,
    PropagatingInOut,
    ReleaseSubdir,
    Reporter,
    SourceDir,
    StreamingQuality,
    TagAgenda,
    TagMapping,
    ThemePropagatingInOut,
    Track,
    TrackNumber,
    TrackNumbering,
    UpdateError
};
use crate::manifest::read_release_manifest;
use crate::pick_best_cover_image;

#[derive(Clone, Debug)]
pub struct Extra {
    pub file_meta: FileMeta,
    pub sanitized_filename: String
}

#[derive(Clone, Copy, Debug)]
pub enum Presentation {
    Album,
    Podcast
}

#[derive(Clone, Debug)]
pub struct Release {
    /// Artist names/aliases that should be mapped to this release, as specified as
    /// an override in the manifest.
    pub artists_from_manifest: Vec<String>,
    pub copy_link: PropagatingInOut<bool>,
    pub cover: Option<DescribedImage>,
    pub date: Option<NaiveDate>,
    pub dir_errors: Vec<String>,
    pub dirless_tracks: Vec<Arc<Track>>,
    pub dirs: Vec<ReleaseSubdir>,
    pub download_codes: PropagatingInOut<Vec<String>>,
    pub embedding: PropagatingInOut<bool>,
    /// Additional files that are included in the download archive,
    /// such as additional images, liner notes, etc.
    pub extras: Vec<Extra>,
    // TODO: Differentiate between release_extras_label and track_extras_label?
    pub extras_label: Option<String>,
    pub feeds: PropagatingInOut<Feeds>,
    pub index_page: bool,
    pub links: Vec<Link>,
    /// Whether an m3u playlist should be generated and provided on the release page
    pub m3u: PropagatingInOut<bool>,
    pub manifest_errors: Vec<String>,
    pub more: Option<String>,
    /// Optional custom label for the button that (by default) says "More" on the
    /// release page and points to additional long-form content for the release.
    pub more_label: NonPropagatingInOut<Option<String>>,
    pub offline: bool,
    pub opengraph: NonPropagatingInOut<bool>,
    pub payment_info: PropagatingInOut<Option<String>>,
    pub permalink: Option<Permalink>,
    pub podcast: PodcastPropagatingInOut,
    pub presentation: Presentation,
    pub release_download_access: PropagatingInOut<DownloadAccess>,
    pub release_download_formats: PropagatingInOut<Vec<DownloadFormat>>,
    pub release_extra_downloads: PropagatingInOut<ExtraDownloads>,
    pub release_price: PropagatingInOut<Price>,
    pub source_dir: SourceDir,
    /// Whether players should offer speed controls for this release
    pub speed_controls: PropagatingInOut<bool>,
    pub streaming_quality: PropagatingInOut<StreamingQuality>,
    pub synopsis: Option<String>,
    pub tag_agenda: PropagatingInOut<TagAgenda>,
    pub theme: ThemePropagatingInOut,
    /// The title as explicitly set in the manifest
    pub title_from_manifest: Option<String>,
    /// The title as heuristically determined by picking the 'album' tag that
    /// features on the most tracks
    pub title_from_tags: Option<String>,
    pub track_download_access: PropagatingInOut<DownloadAccess>,
    pub track_download_formats: PropagatingInOut<Vec<DownloadFormat>>,
    pub track_extra_downloads: PropagatingInOut<bool>,
    pub track_numbering: PropagatingInOut<TrackNumbering>,
    pub track_price: PropagatingInOut<Price>,
    pub unlisted: bool,
    pub unlock_info: PropagatingInOut<Option<String>>
}

impl Hash for Extra {
    /// When we compute the hash of an extra we specifically don't factor in
    /// its source path (file_meta.path). If the file has the same size,
    /// modification date and target filename (sanitized_filename, as it is
    /// used for a release archive or separate extra download asset) we
    /// practically consider it the same file in two builds.
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.file_meta.modified.hash(state);
        self.file_meta.size.hash(state);
        self.sanitized_filename.hash(state);
    }
}

impl Extra {
    pub fn new(file_meta: FileMeta) -> Extra {
        let sanitized_filename = sanitize(file_meta.path.file_name().unwrap().to_string_lossy());

        Extra {
            file_meta,
            sanitized_filename
        }
    }
}

impl Release {
    /// Returns the main and support artists for this release, factoring in
    /// false aliases specified for artists at the catalog level.
    pub fn artists(&self, catalog: &Catalog) -> (Vec<String>, Vec<String>) {
        let mut support_artists = Vec::new();

        let tracks = self.tracks_ref();

        // If the artists were overridden in the manifest,
        // use this as first choice
        if !self.artists_from_manifest.is_empty() {
            let main_artists_from_manifest = self.artists_from_manifest.clone();

            // All track artists that are not already stored as main_artists
            // are now added as support_artists.
            for track in &tracks {
                for track_artist in track.artists(catalog) {
                    if !main_artists_from_manifest.contains(&track_artist) &&
                        !support_artists.contains(&track_artist) {
                        support_artists.push(track_artist.clone());
                    }
                }
            }

            return (main_artists_from_manifest, support_artists);
        }

        // If there is at least one track whose tags specify an "album
        // artist", we collect the album artists from the tags of all
        // tracks (additively), as our second choice
        if tracks
            .iter()
            .any(|track| {
                track.audio_view.as_ref().is_some_and(|audio_view|
                    !audio_view.tag_meta.album_artists().is_empty()
                )
            })
        {
            let mut main_artists_from_album_artist_tags = Vec::new();

            for track in &tracks {
                if let Some(audio_view) = &track.audio_view {
                    for artist in audio_view.tag_meta.album_artists() {
                        if !main_artists_from_album_artist_tags.contains(artist) {
                            main_artists_from_album_artist_tags.push(artist.clone());
                        }
                    }
                }
            }

            // All (regular) track artists that are not already stored as
            // main_artists are now added as support_artists.
            for track in &tracks {
                for track_artist in track.artists(catalog) {
                    if !main_artists_from_album_artist_tags.contains(&track_artist) &&
                        !support_artists.contains(&track_artist) {
                        support_artists.push(track_artist);
                    }
                }
            }

            return (main_artists_from_album_artist_tags, support_artists);
        }

        // As third choice we select the artist(s) that appear in the "artist"
        // tag on the highest number of tracks.
        struct TrackArtistAppearances {
            artist: String,
            count: usize
        }

        let mut track_artist_appearances: Vec<TrackArtistAppearances> = Vec::new();

        for track in &tracks {
            for track_artist in track.artists(catalog) {
                if let Some(appearances) = &mut track_artist_appearances
                    .iter_mut()
                    .find(|appearances| appearances.artist == track_artist)
                {
                    appearances.count += 1;
                } else {
                    let appearances = TrackArtistAppearances {
                        artist: track_artist,
                        count: 1
                    };

                    track_artist_appearances.push(appearances);
                }
            }
        }

        // Sort most often occuring artist(s) to the start of the Vec
        track_artist_appearances.sort_by(|a, b| b.count.cmp(&a.count));

        let max_appearances = track_artist_appearances
            .first()
            .map(|appearances| appearances.count)
            .unwrap_or(0);

        let mut main_artists_from_most_recurring_artist_tags = Vec::new();

        for appearances in track_artist_appearances {
            if appearances.count == max_appearances {
                main_artists_from_most_recurring_artist_tags.push(appearances.artist);
            } else {
                support_artists.push(appearances.artist);
            }
        }

        (main_artists_from_most_recurring_artist_tags, support_artists)
    }

    /// Computes a signature for this release (which factors in the
    /// whole "dependency graph" for release archives), and uses the
    /// signature to get (or newly create) a cache-backed archives handle
    /// used to obtain or compute the actual archives.
    ///
    /// It is critical that every last detail of this hashing implementation
    /// stays the same - unless explicitly needed of course - because this signature
    /// makes or breaks finding cached archives.
    pub fn get_or_create_archives(
        &self,
        cache: &Mutex<Cache>,
        catalog: &Catalog
    ) -> Arc<Archives> {
        let mut hasher = DefaultHasher::new();

        // TODO: Consider further if there are aspects of the dependency graph missing
        //       that need to be included in the hash signature.
        // TODO: Are the filenames represented at all? Should they? (With which filename
        //       the tracks and extras and cover are written into the zip)

        if let Some(described_image) = &self.cover {
            // The image description is not used for building release archives,
            // so we only hash the image itself
            described_image.hash(&mut hasher);
        }

        if self.release_extra_downloads.resolved().bundled && !self.extras.is_empty() {
            // There is no relevant order for extras, they are just included in the zip as
            // files. For hashing we need to ensure a stable order, and as there is no such
            // guarantee coming from where they are initialized, we sort them here.
            let mut extras_sorted = self.extras.clone();
            extras_sorted.sort_by(|a, b| a.sanitized_filename.cmp(&b.sanitized_filename));
            extras_sorted.hash(&mut hasher);
        }

        self.title().hash(&mut hasher);

        // TODO: TrackNumbering could also be part of signature (how the files are numbered in the filename!)
        for (track, track_number) in self.tracks_ref()
            .iter()
            .zip(TrackNumber(1))
        {
            if let Some(audio_view) = &track.audio_view {
                let tag_mapping = TagMapping::for_multitrack_track(
                    audio_view,
                    catalog,
                    self,
                    track,
                    track_number
                );

                tag_mapping.hash(&mut hasher);
                audio_view.hash.hash(&mut hasher);
            }

            if let Some(described_image) = &track.cover {
                // The image description is not used so we only hash the image itself
                described_image.hash(&mut hasher);
            }

            if self.release_extra_downloads.resolved().bundled &&
                *track.extra_downloads.resolved() &&
                !track.extras.is_empty()
            {
                // There is no relevant order for extras, they are just included in the zip as
                // files. For hashing we need to ensure a stable order, and as there is no such
                // guarantee coming from where they are initialized, we sort them here.
                let mut extras_sorted = track.extras.clone();
                extras_sorted.sort_by(|a, b| a.sanitized_filename.cmp(&b.sanitized_filename));
                extras_sorted.hash(&mut hasher);
            }
        }

        let signature = hasher.finish();

        cache.lock().unwrap().get_or_create_archives(signature)
    }

    pub fn dir_name(&self) -> &str {
        self.source_dir.last_component_unchecked()
    }

    pub fn download_assets_available(&self) -> bool {
        !self.release_download_formats.resolved().is_empty() ||
        (
            (
                self.release_extra_downloads.resolved().bundled ||
                self.release_extra_downloads.resolved().separate
            ) &&
            !self.extras.is_empty()
        )
    }

    pub fn new(
        propagation: Propagation,
        source_dir: SourceDir
    ) -> Release {
        Release {
            artists_from_manifest: Vec::new(),
            copy_link: propagation.copy_link.into(),
            cover: None,
            date: None,
            dir_errors: Vec::new(),
            dirless_tracks: Vec::new(),
            dirs: Vec::new(),
            download_codes: propagation.download_codes.into(),
            embedding: propagation.embedding.into(),
            extras: Vec::new(),
            extras_label: None,
            feeds: propagation.feeds.into(),
            index_page: false,
            links: Vec::new(),
            m3u: propagation.m3u.into(),
            manifest_errors: Vec::new(),
            more: None,
            more_label: propagation.more_label.into(),
            offline: false,
            opengraph: propagation.opengraph.into(),
            payment_info: propagation.payment_info.into(),
            permalink: None,
            podcast: propagation.podcast.into(),
            presentation: Presentation::Album,
            release_download_access: propagation.release_download_access.into(),
            release_download_formats: propagation.release_download_formats.into(),
            release_extra_downloads: propagation.release_extra_downloads.into(),
            release_price: propagation.release_price.into(),
            source_dir,
            speed_controls: propagation.speed_controls.into(),
            streaming_quality: propagation.streaming_quality.into(),
            synopsis: None,
            tag_agenda: propagation.tag_agenda.into(),
            theme: propagation.theme.into(),
            title_from_manifest: None,
            title_from_tags: None,
            track_download_access: propagation.track_download_access.into(),
            track_download_formats: propagation.track_download_formats.into(),
            track_extra_downloads: propagation.track_extra_downloads.into(),
            track_price: propagation.track_price.into(),
            track_numbering: propagation.track_numbering.into(),
            unlisted: false,
            unlock_info: propagation.unlock_info.into()
        }
    }

    /// Returns either the manually specified permalink from the manifest, or
    /// a permalink dynamically generated from the title
    pub fn permalink(&self) -> Permalink {
        match &self.permalink {
            Some(permalink) => permalink.clone(),
            None => {
                Permalink::generate(&self.title())
            }
        }
    }

    pub fn propagate(&self, origin: &Origin) -> Propagation {
        Propagation {
            copy_link: self.copy_link.propagate(origin),
            download_codes: self.download_codes.propagate(origin),
            embedding: self.embedding.propagate(origin),
            feeds: self.feeds.propagate(origin),
            m3u: self.m3u.propagate(origin),
            more_label: self.more_label.propagate(origin),
            opengraph: self.opengraph.propagate(origin),
            payment_info: self.payment_info.propagate(origin),
            podcast: self.podcast.propagate(origin),
            release_download_access: self.release_download_access.propagate(origin),
            release_download_formats: self.release_download_formats.propagate(origin),
            release_extra_downloads: self.release_extra_downloads.propagate(origin),
            release_price: self.release_price.propagate(origin),
            speed_controls: self.speed_controls.propagate(origin),
            streaming_quality: self.streaming_quality.propagate(origin),
            tag_agenda: self.tag_agenda.propagate(origin),
            theme: self.theme.propagate(origin),
            track_download_access: self.track_download_access.propagate(origin),
            track_download_formats: self.track_download_formats.propagate(origin),
            track_extra_downloads: self.track_extra_downloads.propagate(origin),
            track_price: self.track_price.propagate(origin),
            track_numbering: self.track_numbering.propagate(origin),
            unlock_info: self.unlock_info.propagate(origin)
        }
    }

    /// Returns all non-unlisted tracks on the release as references
    /// (constrained to the current thread and release lifetime).
    pub fn public_tracks_ref<'a>(&'a self) -> Vec<&'a Track> {
        fn recursively_append<'a>(
            release_subdir: &'a ReleaseSubdir,
            tracks: &mut Vec<&'a Track>
        ) {
            match release_subdir {
                ReleaseSubdir::Group(release_group) => {
                    for dir in &release_group.dirs {
                        recursively_append(dir, tracks);
                    }
                }
                ReleaseSubdir::Invalid(_) => (),
                ReleaseSubdir::Track(track) => {
                    if !track.unlisted {
                        tracks.push(track);
                    }
                }
            }
        }

        let mut tracks: Vec<&Track> = Vec::new();

        for track in &self.dirless_tracks {
            if !track.unlisted {
                tracks.push(track);
            }
        }

        for dir in &self.dirs {
            recursively_append(dir, &mut tracks)
        }

        tracks
    }

    pub fn read_dir<R: Reporter>(
        cache: &Mutex<Cache>,
        context: &Context,
        fair_dir: FairDir,
        processing: &Processing<R>,
        propagation: Propagation
    ) -> Result<Arc<Release>, io::Error> {
        let source_dir = fair_dir.source_dir(context);

        let origin = Origin::Release(source_dir.clone());

        let mut release = Release::new(
            propagation,
            source_dir.clone()
        );

        if let Some(release_manifest) = &fair_dir.release_manifest {
            info!("Reading release manifest {}", release_manifest.display());

            read_release_manifest(
                cache,
                context,
                &fair_dir.path,
                release_manifest,
                &mut release,
            );
        }

        for dir_path in &fair_dir.dirs {
            let release_subdir = ReleaseSubdir::read(
                cache,
                context,
                dir_path,
                processing,
                release.propagate(&origin)
            )?;

            release.dirs.push(release_subdir);
        }

        for audio_path in &fair_dir.audio_files {
            let mut track = Track::new(
                release.propagate(&origin),
                source_dir.clone()
            );

            let extension = audio_path.extension()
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

                // TODO: In this case there is no directory at all (maybe a
                // more generic name for these other errors would be
                // better?)
                track.dir_errors.push(error);
            }

            track.audio_view = Some(audio_view);

            release.dirless_tracks.push(Arc::new(track));
        }

        // Process bare image paths into ImageRc representations
        let images: Vec<ImageView> = fair_dir.image_files
            .into_iter()
            .map(|image_path| {
                let path_relative_to_catalog = image_path.strip_prefix(&context.catalog_dir).unwrap();

                info!("Reading image {}", path_relative_to_catalog.display());

                cache.lock().unwrap().get_or_create_image(context, path_relative_to_catalog)
            })
            .collect();

        // TODO: Print warning if all tracks have track numbers as tags
        // but they don't start at 0/1 and don't increase monotonically
        // (must happen elsewhere though)

        // TODO: Print warning if only some tracks have track numbers as
        // tags (must happen elsewhere though)

        // TODO: This has to happen elsewhere - dynamically at usage time
        // (UI)/preprocess time, OR we have an interior mutable payload
        // inside each Arc<Track> that allows to recompute this afterwards.
        // The latter could be implemented using Mutex<HeuristicFilenameMeta>
        // or OnceLock (https://doc.rust-lang.org/std/sync/struct.OnceLock.html)
        // or (less likely) LazyLock (https://doc.rust-lang.org/std/sync/struct.LazyLock.html)
        //
        // HeuristicFilenameMeta::compute(&mut dirless_tracks);

        // TODO: This has to happen at fetch/use time, we can't even sort
        // them right now as the tracks are spread across dirless_tracks
        // and nested within dirs
        //
        // release_tracks.sort_by(|track_a, track_b| {
        //     let track_number_a = track_a.track_number();
        //     let track_number_b = track_b.track_number();

        //     match (track_number_a, track_number_b) {
        //         (Some(a_track_number), Some(b_track_number)) => a_track_number.cmp(&b_track_number),
        //         (Some(_), None) => Ordering::Less,
        //         (None, Some(_)) => Ordering::Greater,
        //         (None, None) => {
        //             // If both tracks have no track number, sort by original
        //             // source file name instead

        //             let file_name_a = track_a.audio
        //                 .as_ref()
        //                 .map(|audio| audio.file_meta.path.file_name().unwrap());

        //             let file_name_b = track_b.audio
        //                 .as_ref()
        //                 .map(|audio| audio.file_meta.path.file_name().unwrap());

        //             file_name_a.cmp(&file_name_b)
        //         }
        //     }
        // });

        if release.cover.is_none() && !images.is_empty() {
            release.cover = pick_best_cover_image(&images);
        }

        // TODO: This has to happen later (as a combined check/notice scanning the entire site tree)
        // if cover.as_ref().is_some_and(|described_image| described_image.description.is_none()) {
        //     warn_discouraged!("The cover image for release '{}' is missing an image description.", title);
        // }

        for image in images {
            if let Some(described_image) = &release.cover {
                // If the image we're iterating is the cover image for this release
                // we don't include it as an extra (as it would be redundant).
                if image.file_meta.path == described_image.file_meta.path {
                    continue
                }
            }

            let extra = Extra::new(image.file_meta.clone());
            release.extras.push(extra);
        }

        for extra_path in fair_dir.extra_files {
            let path_relative_to_catalog = extra_path.strip_prefix(&context.catalog_dir).unwrap();
            let file_meta = FileMeta::new(context, path_relative_to_catalog);
            release.extras.push(Extra::new(file_meta));
        }

        Ok(Arc::new(release))
    }

    /// Determines the title either directly from the manifest, or by scanning
    /// the tags metadata on the tracks for the most often recurring 'album'
    /// tag.
    pub fn title(&self) -> String {
        // If the title is set/overriden in the manifest, use this as first choice
        if let Some(title_from_manifest) = &self.title_from_manifest {
            return title_from_manifest.to_string();
        }

        // To implicitly obtain the release title we get
        // the 'album' metadata from each track in a release. As
        // each track in a release could have a different 'album'
        // specified, we count how often each distinct 'album'
        // tag is present on a track in the release, and then
        // we select the 'album' title we've encountered most.
        struct AlbumTagAppearances {
            count: usize,
            title: String
        }

        let mut album_tag_appearances: Vec<AlbumTagAppearances> = Vec::new();

        for track in &self.tracks_ref() {
            if let Some(audio_view) = &track.audio_view {
                if let Some(title) = audio_view.tag_meta.album() {
                    if let Some(appearances) = &mut album_tag_appearances
                        .iter_mut()
                        .find(|appearances| title == &appearances.title) {
                        appearances.count += 1;
                    } else {
                        let appearances = AlbumTagAppearances {
                            count: 1,
                            title: title.to_string()
                        };

                        album_tag_appearances.push(appearances);
                    }
                }
            }
        }

        // Sort most often occuring title to the end of the Vec
        album_tag_appearances.sort_by(|a, b| a.count.cmp(&b.count));

        match album_tag_appearances.pop() {
            Some(appearances) => appearances.title,
            None => {
                // Fall back to directory name
                self.source_dir.last_component_unchecked().to_string()
            }
        }
    }

    /// Returns all tracks on the release as as atomically counted
    /// references (freely movable and cloneable across threads).
    pub fn tracks_arc(&self) -> Vec<Arc<Track>> {
        fn recursively_append<'a>(
            release_subdir: &'a ReleaseSubdir,
            tracks: &mut Vec<Arc<Track>>
        ) {
            match release_subdir {
                ReleaseSubdir::Group(release_group) => {
                    for dir in &release_group.dirs {
                        recursively_append(dir, tracks);
                    }
                }
                ReleaseSubdir::Invalid(_) => (),
                ReleaseSubdir::Track(track) => {
                    tracks.push(Arc::clone(track));
                }
            }
        }

        let mut tracks = Vec::new();

        for track in &self.dirless_tracks {
            tracks.push(Arc::clone(track));
        }

        for dir in &self.dirs {
            recursively_append(dir, &mut tracks)
        }

        tracks
    }

    /// Returns all tracks on the release as references (constrained to the
    /// current thread and release lifetime).
    pub fn tracks_ref<'a>(&'a self) -> Vec<&'a Track> {
        fn recursively_append<'a>(
            release_subdir: &'a ReleaseSubdir,
            tracks: &mut Vec<&'a Track>
        ) {
            match release_subdir {
                ReleaseSubdir::Group(release_group) => {
                    for dir in &release_group.dirs {
                        recursively_append(dir, tracks);
                    }
                }
                ReleaseSubdir::Invalid(_) => (),
                ReleaseSubdir::Track(track) => {
                    tracks.push(track);
                }
            }
        }

        let mut tracks: Vec<&Track> = Vec::new();

        for track in &self.dirless_tracks {
            tracks.push(track);
        }

        for dir in &self.dirs {
            recursively_append(dir, &mut tracks)
        }

        tracks
    }

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>,
        source_dir: &SourceDir
    ) {
        if source_dir.is_direct_descendant_of(&self.source_dir) {
            // Add/replace a direct descendant of the release dir

            let path = context.catalog_dir.join(source_dir.filesystem_relative());

            let release_subdir_new = ReleaseSubdir::read(
                cache,
                context,
                &path,
                processing,
                self.propagate(&Origin::Release(self.source_dir.clone()))
            ).unwrap();

            if let Some(release_subdir) = self.dirs
                .iter_mut()
                .find(|release_subdir| release_subdir.source_dir() == source_dir)
            {
                *release_subdir = release_subdir_new;
            } else {
                self.dirs.push(release_subdir_new);
            }
        } else {
            // Update a deeper descendant of the release dir

            if let Some(release_subdir) = self.dirs
                .iter_mut()
                .find(|release_subdir| source_dir.starts_with(release_subdir.source_dir()))
            {
                release_subdir.update_descendant_from_filesystem(
                    cache,
                    context,
                    processing,
                    source_dir
                );
            }
        }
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
            .join("release.eno");

        fs::write(manifest_path, eno)?;

        Ok(())
    }
}
