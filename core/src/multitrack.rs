// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Ordering;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, NaiveDate, Utc};
use log::info;
use sanitize_filename::sanitize;
use serde::{Deserialize, Serialize};

use faircamp_util::ffs;

use crate::{
    Archives,
    Cache,
    Context,
    CoverGenerator,
    DerivedScope,
    DownloadAccess,
    DownloadFormat,
    DownloadLink,
    Error,
    ExtraDownloads,
    FairDir,
    Feeds,
    FileMeta,
    HeuristicFilenameMeta,
    ImageView,
    Link,
    Locale,
    Manifest,
    MultitrackSubdir,
    Origin,
    Permalink,
    PlatformIntegration,
    PodcastCategory,
    Price,
    ProcTrackOrder,
    Processing,
    Reporter,
    Scope,
    Site,
    SiteCheck,
    SiteDefaultChains,
    SourcePath,
    TagMapping,
    Theme,
    ThemePaint,
    Track,
    TrackDefaultChains,
    TrackGroup,
    TrackOrder,
    UnrecognizedSettingError,
    UpdateError
};

mod multitrack_defaults;
mod multitrack_manifest;
mod multitrack_settings;
mod proc_multitrack;

pub use multitrack_defaults::{
    MultitrackAndTrackDefaultChains,
    MultitrackDefaultChains,
    MultitrackDefaults
};
pub use multitrack_manifest::MultitrackManifest;
pub use multitrack_settings::MultitrackSettings;
pub use proc_multitrack::ProcMultitrack;

#[derive(Clone, Debug)]
pub struct Extra {
    pub file_meta: FileMeta,
    pub sanitized_filename: String
}

#[derive(Clone, Debug)]
pub struct Multitrack {
    pub automatic_cover: Option<ImageView>,
    pub default_chains: MultitrackAndTrackDefaultChains,
    pub dir_errors: Vec<String>,
    pub dirless_tracks: Vec<Arc<Track>>,
    pub dirs: Vec<MultitrackSubdir>,
    /// Additional files that are included in the download archive,
    /// such as additional images, liner notes, etc.
    pub extras: Vec<Extra>,
    pub manifest: Manifest<MultitrackManifest>,
    pub source_path: SourcePath
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub enum Presentation {
    Album,
    Podcast
}

pub struct TrackWithGroups<'a> {
    pub groups: Vec<&'a TrackGroup>,
    pub track: &'a Track
}

impl Hash for Extra {
    /// When we compute the hash of an extra we specifically don't factor in
    /// its source path (file_meta.path). If the file has the same size,
    /// modification date and target filename (sanitized_filename, as it is
    /// used for a multitrack archive or separate extra download asset) we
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

impl Multitrack {
    fn apply_manifest(
        &mut self,
        cache: &Mutex<Cache>,
        content: String,
        context: &Context,
    ) {
        if let Ok(document) = self.manifest.read(content) {
            let allowed_scopes = [
                DerivedScope::explicit(Scope::Multitrack),
                DerivedScope::implicit(Scope::Multitrack),
                DerivedScope::explicit(Scope::Track)
            ];

            let dir = context.site_dir.join(self.source_path.filesystem_relative());

            for element in document.elements() {
                let (key, scope) = DerivedScope::extract(element.key(), Scope::Multitrack);

                let result = match *scope {
                    Scope::Artist |
                    Scope::Catalog |
                    Scope::Site => {
                        let error = UnrecognizedSettingError::bad_scope(allowed_scopes.to_vec());
                        Err(error)
                    }
                    Scope::Multitrack => {
                        self.manifest.settings.multitrack.read(
                            cache,
                            context,
                            &dir,
                            element,
                            scope.explicit,
                            key
                        )
                    }
                    Scope::Track => {
                        self.manifest.settings.track.read(
                            cache,
                            context,
                            &dir,
                            element,
                            key
                        )
                    }
                    Scope::Universal => {
                        self.manifest.settings.universal.read(
                            cache,
                            context,
                            &dir,
                            element,
                            key
                        )
                    }
                };

                if let Err(error) = result {
                    self.manifest.register_unrecognized(
                        element,
                        error,
                        key,
                        scope
                    );
                }
            }
        }
    }

    /// Returns the artists for this multitrack release, either as explicitly
    /// overridden in manifests or derived from the public tracks of the
    /// release, factoring in false aliases specified for artists at the site
    /// level.
    pub fn artists(&self, site: &Site) -> Vec<String> {
        let tracks = self.public_tracks_unsorted();

        // If the artists were overridden in the multitrack manifest or
        // through a default in a parent manifest, use this as first choice
        if let Some(artists_from_manifest) = self.manifest.settings.multitrack.artists
            .value()
            .or(self.manifest.settings.universal.artists.value())
            .or(self.default_chains.multitrack.artists.closest())
        {
            return artists_from_manifest.clone();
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
            let mut artists_from_album_artist_tags = Vec::new();

            for track in &tracks {
                if let Some(audio_view) = &track.audio_view {
                    for artist in audio_view.tag_meta.album_artists() {
                        if !artists_from_album_artist_tags.contains(artist) {
                            artists_from_album_artist_tags.push(artist.clone());
                        }
                    }
                }
            }

            return site.dealias_artists(&artists_from_album_artist_tags);
        }

        // As third choice we select the artist(s) that appear in the "artist"
        // tag on the highest number of tracks.
        struct TrackArtistAppearances {
            artist: String,
            count: usize
        }

        let mut track_artist_appearances: Vec<TrackArtistAppearances> = Vec::new();

        for track in &tracks {
            for track_artist in track.artists(site) {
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

        let mut artists_from_most_recurring_artist_tags = Vec::new();

        for appearances in track_artist_appearances {
            if appearances.count == max_appearances {
                artists_from_most_recurring_artist_tags.push(appearances.artist);
            }
        }

        artists_from_most_recurring_artist_tags
    }

    pub fn check(&self, site_check: &mut SiteCheck) {
        // Directory errors
        for dir_error in &self.dir_errors {
            let error = Error::with_source_path(self.source_path.clone(), dir_error);
            site_check.error(error);
        }

        // Manifest errors
        self.manifest.check(
            site_check,
            &self.source_path.join_file("multitrack.eno")
        );

        // Warning about payment info being missing when paycurtain is enabled
        if matches!(self.download_access(), DownloadAccess::Paycurtain) {
            if self.payment_info().is_none() {
                let title = self.title();
                let message = format!("No payment info specified for multitrack '{title}', no purchase/download option will be displayed for this release.");
                site_check.warning(message);
            }
        }

        // Check dirless tracks
        for track in &self.dirless_tracks {
            track.check(site_check);
        }

        // Check subdirectories
        for multitrack_subdir in &self.dirs {
            multitrack_subdir.check(site_check);
        }
    }

    pub fn copy_link(&self) -> bool {
        self.manifest.settings.multitrack.copy_link
            .value()
            .or(self.manifest.settings.universal.copy_link.value())
            .or(self.default_chains.multitrack.copy_link.closest())
            .map(|enabled_bool| enabled_bool.into())
            .unwrap_or(true)
    }

    pub fn cover(&self) -> Option<&ImageView> {
        self.manifest.settings.multitrack.cover
            .value()
            .map(|image_reference| &image_reference.image_view)
            .or_else(|| {
                self.automatic_cover
                    .as_ref()
                    .map(|image_view| image_view)
            })
    }

    pub fn cover_description(&self) -> Option<&String> {
        self.manifest.settings.multitrack.cover_description
            .value()
            .map(|image_description| image_description.content())
    }

    /// Returns the artists for this multitrack only as automatically derived
    /// from the tags on public tracks, not taking into account an explicit
    /// artists override in the multitrack manifest, factoring in false
    /// aliases specified for artists at the site level.
    pub fn derived_artists(&self, site: &Site) -> Vec<String> {
        let tracks = self.public_tracks_unsorted();

        // If there is at least one track whose tags specify an "album
        // artist", we collect the album artists from the tags of all
        // tracks (additively), as our first choice
        if tracks
            .iter()
            .any(|track| {
                track.audio_view.as_ref().is_some_and(|audio_view|
                    !audio_view.tag_meta.album_artists().is_empty()
                )
            })
        {
            let mut artists_from_album_artist_tags = Vec::new();

            for track in &tracks {
                if let Some(audio_view) = &track.audio_view {
                    for artist in audio_view.tag_meta.album_artists() {
                        if !artists_from_album_artist_tags.contains(artist) {
                            artists_from_album_artist_tags.push(artist.clone());
                        }
                    }
                }
            }

            return site.dealias_artists(&artists_from_album_artist_tags);
        }

        // As second choice we select the artist(s) that appear in the "artist"
        // tag on the highest number of tracks.
        struct TrackArtistAppearances {
            artist: String,
            count: usize
        }

        let mut track_artist_appearances: Vec<TrackArtistAppearances> = Vec::new();

        for track in &tracks {
            for track_artist in track.artists(site) {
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

        let mut artists_from_most_recurring_artist_tags = Vec::new();

        for appearances in track_artist_appearances {
            if appearances.count == max_appearances {
                artists_from_most_recurring_artist_tags.push(appearances.artist);
            }
        }

        artists_from_most_recurring_artist_tags
    }

    pub fn dir_name(&self) -> &str {
        self.source_path.final_dir_unchecked()
    }

    pub fn discoverable(&self) -> bool {
        self.manifest.settings.multitrack.discoverable
            .value()
            .or(self.manifest.settings.universal.discoverable.value())
            .or(self.default_chains.multitrack.discoverable.closest())
            .map(|yes_bool| yes_bool.into())
            .unwrap_or(true)
    }

    pub fn download_access(&self) -> DownloadAccess {
        self.manifest.settings.multitrack.download_access
            .value()
            .copied()
            .or(self.manifest.settings.universal.download_access.value().copied())
            .or(self.default_chains.multitrack.download_access.closest().copied())
            .unwrap_or(DownloadAccess::Free)
    }

    pub fn download_assets_available(&self) -> bool {
        !self.download_formats().is_empty() ||
        (self.extra_downloads().enabled() && !self.extras.is_empty())
    }

    pub fn download_codes(&self) -> &[String] {
        self.manifest.settings.multitrack.download_codes
            .value()
            .or(self.manifest.settings.universal.download_codes.value())
            .or(self.default_chains.multitrack.download_codes.closest())
            .map(|vec| vec.as_slice())
            .unwrap_or(&[])
    }

    pub fn download_formats(&self) -> &[DownloadFormat] {
        self.manifest.settings.multitrack.download_formats
            .value()
            .or(self.manifest.settings.universal.download_formats.value())
            .or(self.default_chains.multitrack.download_formats.closest())
            .map(|download_formats| download_formats.as_slice())
            .unwrap_or(&[])
    }

    pub fn download_links(&self) -> &[DownloadLink] {
        self.manifest.settings.multitrack.download_links
            .value()
            .or(self.manifest.settings.universal.download_links.value())
            .or(self.default_chains.multitrack.download_links.closest())
            .map(|vec| vec.as_slice())
            .unwrap_or(&[])
    }

    pub fn embedding(&self) -> bool {
        self.manifest.settings.multitrack.embedding
            .value()
            .or(self.manifest.settings.universal.embedding.value())
            .or(self.default_chains.multitrack.embedding.closest())
            .map(|enabled_bool| enabled_bool.into())
            .unwrap_or(false)
    }

    /// Whether at least one track requested embeds. Offline tracks are not
    /// included in the determination.
    pub fn embeds_requested(&self) -> bool {
        for track in &self.dirless_tracks {
            if !track.offline() && track.embedding() {
                return true;
            }
        }

        fn recursive_check(multitrack_subdir: &MultitrackSubdir) -> bool {
            match multitrack_subdir {
                MultitrackSubdir::Invalid(_) => false,
                MultitrackSubdir::Group(multitrack_subdir) => {
                    multitrack_subdir.dirs
                        .iter()
                        .any(|multitrack_subdir| recursive_check(multitrack_subdir))
                }
                MultitrackSubdir::Track(track) => {
                    !track.offline() && track.embedding()
                }
            }
        }

        self.dirs
            .iter()
            .any(|multitrack_subdir| recursive_check(multitrack_subdir))
    }

    /// This is only set when the external_page option is specified in the
    /// multitrack manifest. Its presence indicates that we don't generate
    /// an internal multitrack page, but instead link to the multitrack on
    /// an external page.
    pub fn external_page(&self) -> Option<&String> {
        self.manifest.settings.multitrack.external_page
            .value()
            .map(|external_url| external_url.as_string())
    }

    pub fn extra_downloads(&self) -> ExtraDownloads {
        self.manifest.settings.multitrack.extra_downloads
            .value()
            .or(self.manifest.settings.universal.extra_downloads.value())
            .or(self.default_chains.multitrack.extra_downloads.closest())
            .copied()
            .unwrap_or(ExtraDownloads::default())
    }

    /// Optional custom label for any additional files that are supplied
    /// alongside the multitrack release. This affects the labelling on the
    /// website for these files. By default it's "Extras". For now this
    /// does *not* affect how (multitrack-level) extras are written to the
    /// download archives, because they are simply placed in the root of
    /// the archive rather than placed in their own directory (as is done
    /// for bundled track extras though).
    pub fn extras_label(&self) -> Option<&String> {
        self.manifest.settings.multitrack.extras_label
            .value()
            .or(self.manifest.settings.universal.extras_label.value())
            .or(self.default_chains.multitrack.extras_label.closest())
            .map(|filesystem_safe_string| &**filesystem_safe_string)
    }

    pub fn feeds(&self) -> Feeds {
        self.manifest.settings.multitrack.feeds
            .value()
            .or(self.default_chains.multitrack.feeds.closest())
            .cloned()
            .unwrap_or(Feeds::default())
    }

    /// Computes a signature for this multitrack (which factors in the
    /// whole "dependency graph" for multitrack archives), and uses the
    /// signature to get (or newly create) a cache-backed archives handle
    /// used to obtain or compute the actual archives.
    ///
    /// It is critical that every last detail of this hashing implementation
    /// stays the same - unless explicitly needed of course - because this signature
    /// makes or breaks finding cached archives.
    pub fn get_or_create_archives(
        &self,
        cache: &Mutex<Cache>,
        locale: &Locale,
        site: &Site
    ) -> Arc<Archives> {
        let mut archive_hasher = DefaultHasher::new();

        // TODO: Consider further if there are aspects of the dependency graph missing
        //       that need to be included in the hash signature.
        // TODO: Are the filenames represented at all? Should they? (With which filename
        //       the tracks and extras and cover are written into the zip)
        // TODO: Take into account tracks potentially not being written to the archive at
        //       all because they contribute no audio file, no extras, no cover, etc.

        if let Some(image_view) = self.cover() {
            // The image description is not used for building multitrack
            // archives, so we only hash the image's content hash itself
            image_view.hash.hash(&mut archive_hasher);
        }

        if self.extra_downloads().bundled() && !self.extras.is_empty() {
            // There is no relevant order for extras, they are just included in the zip as
            // files. For hashing we need to ensure a stable order, and as there is no such
            // guarantee coming from where they are initialized, we sort them here.
            let mut extras_sorted = self.extras.clone();
            extras_sorted.sort_by(|a, b| a.sanitized_filename.cmp(&b.sanitized_filename));
            extras_sorted.hash(&mut archive_hasher);
        }

        self.title().hash(&mut archive_hasher);

        // We first derive hashes for all tracks rather than directly hashing
        // track details into the archive right away. This way we can sort
        // these (track) hashes before we apply them to the archive hashing
        // process, which we need to do for hash stability.
        let mut track_hashes = self.public_tracks_unsorted()
            .iter()
            .map(|track| {
                let mut track_hasher = DefaultHasher::new();

                if let Some(audio_view) = &track.audio_view {
                    let tag_mapping = TagMapping::for_multitrack_track(
                        audio_view,
                        self,
                        site,
                        track
                    );

                    tag_mapping.hash(&mut track_hasher);
                    audio_view.hash.hash(&mut track_hasher);
                }

                // The image description (or other metadata of the image) is not
                // used, we only hash the hash (!) of the image content itself
                if let Some(described_image) = track.manifest.settings.cover.value() {
                    described_image.hash.hash(&mut track_hasher);
                } else if let Some(image_view) = &track.automatic_cover {
                    image_view.hash.hash(&mut track_hasher);
                }

                if self.extra_downloads().bundled() &&
                    track.extra_downloads().bundled() &&
                    !track.extras.is_empty()
                {
                    // There is no relevant order for extras, they are just included in the zip as
                    // files. For hashing we need to ensure a stable order, and as there is no such
                    // guarantee coming from where they are initialized, we sort them here.
                    let mut extras_sorted = track.extras.clone();
                    extras_sorted.sort_by(|a, b| a.sanitized_filename.cmp(&b.sanitized_filename));
                    extras_sorted.hash(&mut track_hasher);

                    let extras_label = track
                        .extras_label()
                        .map(|string| string.as_str())
                        .unwrap_or(&**locale.translations.extras);

                    extras_label.hash(&mut track_hasher);
                }

                track_hasher.finish()
            })
            .collect::<Vec<_>>();

        // Tracks inside an archive do not have any implicit order. Even if
        // the track numbers imply one, the tracks still are only files. For
        // hash stability it is still crucial for track hashes to be applied
        // in a stable order, therefore we sort the hashes of the tracks.
        track_hashes.sort();

        track_hashes.hash(&mut archive_hasher);

        let signature = archive_hasher.finish();

        cache.lock().unwrap().get_or_create_archives(signature)
    }

    pub fn homepage(&self) -> bool {
        self.manifest.settings.multitrack.homepage.is_set()
    }

    pub fn links(&self) -> &[Link] {
        self.manifest.settings.multitrack.links
            .value()
            .map(|vec| vec.as_slice())
            .unwrap_or(&[])
    }

    pub fn local_page(&self) -> bool {
        self.manifest.settings.multitrack.local_page
            .value()
            .or(self.manifest.settings.universal.local_page.value())
            .or(self.default_chains.multitrack.local_page.closest())
            .map(|yes_bool| yes_bool.into())
            .unwrap_or(true)
    }

    pub fn local_error_count(&self) -> usize {
        let mut count = 0;
        count += self.dir_errors.len();
        self.manifest.count_errors(&mut count);
        count
    }

    /// Whether an m3u playlist should be generated and provided for the
    /// catalog
    pub fn m3u(&self) -> bool {
        self.manifest.settings.multitrack.m3u
            .value()
            .or(self.default_chains.multitrack.m3u.closest())
            .map(|enabled_bool| enabled_bool.into())
            .unwrap_or(false)
    }

    pub fn manifest_path(&self, context: &Context) -> PathBuf {
        context.site_dir
            .join(self.source_path.filesystem_relative())
            .join("multitrack.eno")
    }

    pub fn more(&self) -> Option<&String> {
        self.manifest.settings.multitrack.more.value()
            .map(|multiline_string| &multiline_string.content)
    }

    /// Optional custom label for the button that (by default) says "More" on the
    /// multitrack page and points to additional long-form content for the release.
    pub fn more_label(&self) -> Option<&String> {
        self.manifest.settings.multitrack.more_label
            .value()
            .or(self.manifest.settings.universal.more_label.value())
            .or(self.default_chains.multitrack.more_label.closest())
    }

    pub fn new(
        site_default_chains: SiteDefaultChains,
        source_path: SourcePath
    ) -> Multitrack {
        let default_chains = MultitrackAndTrackDefaultChains::new(site_default_chains);

        let manifest = Manifest::new(MultitrackManifest::new());

        Multitrack {
            automatic_cover: None,
            default_chains,
            dir_errors: Vec::new(),
            dirless_tracks: Vec::new(),
            dirs: Vec::new(),
            extras: Vec::new(),
            manifest,
            source_path
        }
    }

    pub fn offline(&self) -> bool {
        self.manifest.settings.multitrack.offline.is_set()
    }

    pub fn order(&self) -> TrackOrder {
        self.manifest.settings.multitrack.order
            .value()
            .or(self.default_chains.multitrack.order.closest())
            .copied()
            .unwrap_or(TrackOrder::default())
    }

    pub fn outgoing_default_chains(&self) -> TrackDefaultChains {
        let settings = &self.manifest.settings;

        let origin = Origin::Multitrack(self.source_path.clone());

        let mut track_default_chains = self.default_chains.track.clone();

        // Order is crucial here: Universal defaults form the base, but they
        // are superseded by the specific track defaults
        track_default_chains.push_universal_defaults(&settings.universal, &origin);
        track_default_chains.push_track_defaults(&settings.track, &origin);

        track_default_chains
    }

    pub fn payment_info(&self) -> Option<&String> {
        self.manifest.settings.multitrack.payment_info
            .value()
            .or(self.manifest.settings.universal.payment_info.value())
            .or(self.default_chains.multitrack.payment_info.closest())
            .map(|multiline_string| &multiline_string.content)
    }

    /// Returns either the manually specified permalink from the manifest, or
    /// a permalink dynamically generated from the name
    pub fn permalink(&self) -> Permalink {
        if let Some(permalink) = self.manifest.settings.multitrack.permalink.value() {
            return permalink.clone();
        }

        Permalink::generate(&self.title())
    }

    pub fn pick_automatic_cover(paths: &[PathBuf]) -> Option<&Path> {
        struct Candidate<'a> {
            path: &'a Path,
            rank: usize
        }

        let mut candidate_option: Option<Candidate> = None;

        for path in paths {
            let file_stem = path.file_stem().unwrap();

            let rank = if file_stem.eq_ignore_ascii_case("cover") {
                1
            } else if file_stem.eq_ignore_ascii_case("front") {
                2
            } else if file_stem.eq_ignore_ascii_case("album") {
                3
            } else {
                4
            };

            if candidate_option.as_ref().is_none_or(|candidate| rank < candidate.rank) {
                candidate_option = Some(Candidate {
                    path,
                    rank
                });
            }
        }

        candidate_option.map(|candidate| candidate.path)
    }

    pub fn platform_integration(&self) -> PlatformIntegration {
        self.manifest.settings.multitrack.platform_integration
            .value()
            .or(self.manifest.settings.universal.platform_integration.value())
            .or(self.default_chains.multitrack.platform_integration.closest())
            .copied()
            .unwrap_or_default()
    }

    /// Whether at least one track requested platform integration. Offline
    /// tracks are not included in the determination.
    pub fn platform_integration_requested(&self) -> bool {
        for track in &self.dirless_tracks {
            if !track.offline() && track.platform_integration().enabled() {
                return true;
            }
        }

        fn recursive_check(multitrack_subdir: &MultitrackSubdir) -> bool {
            match multitrack_subdir {
                MultitrackSubdir::Invalid(_) => false,
                MultitrackSubdir::Group(multitrack_subdir) => {
                    multitrack_subdir.dirs
                        .iter()
                        .any(|multitrack_subdir| recursive_check(multitrack_subdir))
                }
                MultitrackSubdir::Track(track) => {
                    !track.offline() && track.platform_integration().enabled()
                }
            }
        }

        self.dirs
            .iter()
            .any(|multitrack_subdir| recursive_check(multitrack_subdir))
    }

    pub fn podcast_categories(&self) -> &[PodcastCategory] {
        self.manifest.settings.multitrack.podcast.categories
            .value()
            .or(self.default_chains.multitrack.podcast.categories.closest())
            .map(|vec| vec.as_slice())
            .unwrap_or(&[])
    }

    pub fn podcast_explicit(&self) -> bool {
        self.manifest.settings.multitrack.podcast.explicit
            .value()
            .or(self.manifest.settings.universal.podcast.explicit.value())
            .or(self.default_chains.multitrack.podcast.explicit.closest())
            .map(|yes_bool| yes_bool.into())
            .unwrap_or(false)
    }

    pub fn presentation(&self) -> Presentation {
        self.manifest.settings.multitrack.presentation
            .value()
            .or(self.default_chains.multitrack.presentation.closest())
            .copied()
            .unwrap_or_default()
    }

    pub fn price(&self) -> Price {
        self.manifest.settings.multitrack.price
            .value()
            .or(self.manifest.settings.universal.price.value())
            .or(self.default_chains.multitrack.price.closest())
            .cloned()
            .unwrap_or(Price::default())
    }

    pub fn propagate_default_chains(
        &mut self,
        incoming_default_chains: Option<&SiteDefaultChains>
    ) {
        if let Some(incoming_default_chains) = incoming_default_chains {
            self.default_chains.multitrack = incoming_default_chains.multitrack.clone();
            self.default_chains.track = incoming_default_chains.track.clone();
        }

        let outgoing_default_chains = self.outgoing_default_chains();

        self.dirless_tracks = self.dirless_tracks
            .iter()
            .map(|track| {
                let mut track_mut = (**track).clone();
                track_mut.default_chains = outgoing_default_chains.clone();
                Arc::new(track_mut)
            })
            .collect::<Vec<_>>();

        for dir_mut in self.dirs.iter_mut() {
            dir_mut.propagate_default_chains(&outgoing_default_chains);
        }
    }

    pub fn public(&self) -> bool {
        !self.offline() && !self.unlisted()
    }

    /// Returns all non-offline and non-unlisted tracks on the multitrack,
    /// sorted in the given track order.
    pub fn public_tracks_sorted<'a>(
        &'a self,
        order: ProcTrackOrder
    ) -> Vec<&'a Track> {
        let mut public_tracks = self.public_tracks_unsorted();

        let (comparison, direction) = Track::track_order_comparison_and_direction(order);
        public_tracks.sort_by(|a, b| comparison(a, b, direction));

        public_tracks
    }

    /// Returns all non-offline and non-unlisted tracks on the multitrack as
    /// references (constrained to the current thread and multitrack
    /// lifetime), in no particular order.
    pub fn public_tracks_unsorted<'a>(&'a self) -> Vec<&'a Track> {
        fn recursively_append<'a>(
            multitrack_subdir: &'a MultitrackSubdir,
            tracks: &mut Vec<&'a Track>
        ) {
            match multitrack_subdir {
                MultitrackSubdir::Group(track_group) => {
                    for dir in &track_group.dirs {
                        recursively_append(dir, tracks);
                    }
                }
                MultitrackSubdir::Invalid(_) => (),
                MultitrackSubdir::Track(track) => {
                    if track.public() {
                        tracks.push(track);
                    }
                }
            }
        }

        let mut tracks: Vec<&Track> = Vec::new();

        for track in &self.dirless_tracks {
            if track.public() {
                tracks.push(track);
            }
        }

        for dir in &self.dirs {
            recursively_append(dir, &mut tracks)
        }

        tracks
    }

    pub fn published(&self) -> Option<DateTime<Utc>> {
        self.manifest.settings.multitrack.published.value().copied()
    }

    /// Returns all non-offline tracks on the multitrack, sorted in the given
    /// track order.
    pub fn published_tracks_sorted<'a>(
        &'a self,
        order: ProcTrackOrder
    ) -> Vec<&'a Track> {
        let mut published_tracks = self.published_tracks_unsorted();

        let (comparison, direction) = Track::track_order_comparison_and_direction(order);
        published_tracks.sort_by(|a, b| comparison(a, b, direction));

        published_tracks
    }

    /// Returns all non-offline tracks on the multitrack as references
    /// (constrained to the current thread and multitrack lifetime).
    pub fn published_tracks_unsorted<'a>(&'a self) -> Vec<&'a Track> {
        fn recursively_append<'a>(
            multitrack_subdir: &'a MultitrackSubdir,
            tracks: &mut Vec<&'a Track>
        ) {
            match multitrack_subdir {
                MultitrackSubdir::Group(track_group) => {
                    for dir in &track_group.dirs {
                        recursively_append(dir, tracks);
                    }
                }
                MultitrackSubdir::Invalid(_) => (),
                MultitrackSubdir::Track(track) => {
                    if !track.offline() {
                        tracks.push(track);
                    }
                }
            }
        }

        let mut tracks: Vec<&Track> = Vec::new();

        for track in &self.dirless_tracks {
            if !track.offline() {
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
        site_default_chains: SiteDefaultChains
    ) -> Result<Arc<Multitrack>, ffs::Error> {
        let source_path = fair_dir.source_path(context);

        let mut multitrack = Multitrack::new(
            site_default_chains,
            source_path.clone()
        );

        if let Some(multitrack_manifest) = &fair_dir.multitrack_manifest {
            info!("Reading multitrack manifest {}", multitrack_manifest.display());

            let manifest_content = ffs::read_to_string(multitrack_manifest)?;

            multitrack.apply_manifest(
                cache,
                manifest_content,
                context
            );
        }

        for dir_path in &fair_dir.dirs {
            let multitrack_subdir = MultitrackSubdir::read(
                cache,
                context,
                dir_path,
                processing,
                multitrack.outgoing_default_chains()
            )?;

            multitrack.dirs.push(multitrack_subdir);
        }

        for audio_path in &fair_dir.audio_files {
            let source_path = SourcePath::from_absolute_file_path(context, &audio_path);

            let mut track = Track::new(
                multitrack.outgoing_default_chains(),
                true,
                source_path
            );

            let extension = audio_path.extension()
                .unwrap()
                .to_str()
                .unwrap()
                .to_lowercase()
                .as_str()
                .to_string();

            let path_relative_to_site_dir = audio_path.strip_prefix(&context.site_dir).unwrap();

            info!("Reading track {}", path_relative_to_site_dir.display());

            let audio_view = cache.lock().unwrap().get_or_create_audio_view(
                context,
                &extension,
                processing,
                path_relative_to_site_dir
            )?;

            if let Some(err) = audio_view.tag_meta.error() {
                let path_display = path_relative_to_site_dir.display();
                let error = format!("Encountered a tag extraction error for track '{path_display}' ({err})");

                // TODO: In this case there is no directory at all (maybe a
                // more generic name for these other errors would be
                // better?)
                track.dir_errors.push(error);
            }

            track.audio_view = Some(audio_view);

            multitrack.dirless_tracks.push(Arc::new(track));
        }

        // Process bare image paths into ImageRc representations
        let images: Vec<ImageView> = fair_dir.image_files
            .iter()
            .map(|image_path| {
                let path_relative_to_site_dir = image_path.strip_prefix(&context.site_dir).unwrap();

                info!("Reading image {}", path_relative_to_site_dir.display());

                cache.lock().unwrap()
                    .get_or_create_image_view(context, path_relative_to_site_dir)
            })
            .collect();

        // TODO: Print warning if all tracks have track numbers as tags
        // but they don't start at 0/1 and don't increase monotonically
        // (must happen elsewhere though)

        // TODO: Print warning if only some tracks have track numbers as
        // tags (must happen elsewhere though)

        // We have already read all tracks, so we can compute heuristics for
        // them now
        multitrack.recompute_heuristic_filename_meta();

        if !multitrack.manifest.settings.multitrack.cover.is_set() && !fair_dir.image_files.is_empty() {
            if let Some(image_path) = Multitrack::pick_automatic_cover(&fair_dir.image_files) {
                let path_relative_to_site_dir = PathBuf::from(source_path.filesystem_relative())
                    .join(image_path);

                info!("Reading cover {}", path_relative_to_site_dir.display());

                let image_view = cache.lock().unwrap()
                    .get_or_create_image_view(context, &path_relative_to_site_dir);

                multitrack.automatic_cover = Some(image_view);
            }
        }

        for image in images {
            // If the image we're iterating is the cover image for this
            // multitrack release we don't include it as an extra (as it
            // would be redundant).
            if let Some(described_image) = multitrack.manifest.settings.multitrack.cover.value() {
                if image.file_meta.path == described_image.file_meta.path {
                    continue
                }
            } else if let Some(automatic_image) = &multitrack.automatic_cover {
                if image.file_meta.path == automatic_image.file_meta.path {
                    continue
                }
            }

            let extra = Extra::new(image.file_meta.clone());
            multitrack.extras.push(extra);
        }

        for extra_path in fair_dir.extra_files {
            let path_relative_to_site_dir = extra_path.strip_prefix(&context.site_dir).unwrap();
            let file_meta = FileMeta::new(context, path_relative_to_site_dir);
            multitrack.extras.push(Extra::new(file_meta));
        }

        Ok(Arc::new(multitrack))
    }

    fn recompute_heuristic_filename_meta(&self) {
        HeuristicFilenameMeta::compute(&self.tracks_unsorted());
    }

    /// Regenerates the in-memory content (= stored eno markup) of the
    /// manifest, but notably does not write the manifest file to disk.
    pub fn regenerate_manifest_in_memory(&mut self) -> Result<(), UpdateError> {
        if self.manifest.syntax_error.is_some() {
            return Err(UpdateError::InvalidManifest);
        }

        self.manifest.regenerate();

        Ok(())
    }

    pub fn released(&self) -> Option<NaiveDate> {
        self.manifest.settings.multitrack.released.value().copied()
    }

    pub fn synopsis(&self) -> Option<&String> {
        self.manifest.settings.multitrack.synopsis.value()
            .map(|multiline_string| &multiline_string.content)
    }

    pub fn theme(&self) -> Theme {
        let cover_generator = self.manifest.settings.multitrack.theme.cover_generator
            .value()
            .or(self.manifest.settings.universal.theme.cover_generator.value())
            .or(self.default_chains.multitrack.theme.cover_generator.closest())
            .copied()
            .unwrap_or_default();

        let dark = self.manifest.settings.multitrack.theme.dark
            .value()
            .or(self.manifest.settings.universal.theme.dark.value())
            .or(self.default_chains.multitrack.theme.dark.closest())
            .cloned()
            .unwrap_or(ThemePaint::new());

        let font = self.manifest.settings.multitrack.theme.font
            .value()
            .or(self.manifest.settings.universal.theme.font.value())
            .or(self.default_chains.multitrack.theme.font.closest())
            .copied()
            .unwrap_or_default();

        let light = self.manifest.settings.multitrack.theme.light
            .value()
            .or(self.manifest.settings.universal.theme.light.value())
            .or(self.default_chains.multitrack.theme.light.closest())
            .cloned()
            .unwrap_or(ThemePaint::new());

        let mode = self.manifest.settings.multitrack.theme.mode
            .value()
            .or(self.manifest.settings.universal.theme.mode.value())
            .or(self.default_chains.multitrack.theme.mode.closest())
            .copied()
            .unwrap_or_default();

        let round_corners = self.manifest.settings.multitrack.theme.round_corners
            .value()
            .or(self.manifest.settings.universal.theme.round_corners.value())
            .or(self.default_chains.multitrack.theme.round_corners.closest())
            .map(|enabled_bool| enabled_bool.into())
            .unwrap_or(false);

        let waveforms = self.manifest.settings.multitrack.theme.waveforms
            .value()
            .or(self.manifest.settings.universal.theme.waveforms.value())
            .or(self.default_chains.multitrack.theme.waveforms.closest())
            .copied()
            .unwrap_or_default();

        Theme {
            cover_generator,
            dark,
            font,
            mode,
            light,
            round_corners,
            waveforms
        }
    }

    pub fn theme_cover_generator(&self) -> CoverGenerator {
        self.manifest.settings.multitrack.theme.cover_generator
            .value()
            .or(self.manifest.settings.universal.theme.cover_generator.value())
            .or(self.default_chains.multitrack.theme.cover_generator.closest())
            .copied()
            .unwrap_or_default()
    }

    /// Derives the title by scanning the tags metadata on the tracks for the
    /// most often recurring 'album' tag
    pub fn derived_title(&self) -> Option<String> {
        // To derive the multitrack title we get the 'album' metadata from
        // each track in a multitrack. As each track in a multitrack could
        // have a different 'album' specified, we count how often each
        // distinct 'album' tag is present on a track in the multitrack, and
        // then we select the 'album' title we've encountered most.

        struct AlbumTagAppearances {
            count: usize,
            title: String
        }

        let mut album_tag_appearances: Vec<AlbumTagAppearances> = Vec::new();

        for track in &self.public_tracks_unsorted() {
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

        album_tag_appearances.pop().map(|appearances| appearances.title)
    }

    /// Determines the title either directly from the manifest, by scanning
    /// the tags metadata on the tracks for the most often recurring 'album'
    /// tag, or as last resort falling back to the directory name
    pub fn title(&self) -> String {
        if let Some(title) = self.manifest.settings.multitrack.title.value() {
            // If the title is set/overriden in the manifest, use this as first
            // choice
            title.to_string()
        } else if let Some(derived_title) = self.derived_title() {
            // If a title can be derived from the 'album' tag metadata on the
            // tracks, use this as second choice
            derived_title
        } else {
            // At last, fall back to directory name
            self.source_path.final_dir_unchecked().to_string()
        }
    }

    /// Returns all tracks on the multitrack, in no particular order
    pub fn tracks_unsorted<'a>(&'a self) -> Vec<&'a Track> {
        fn recursively_append<'a>(
            multitrack_subdir: &'a MultitrackSubdir,
            tracks: &mut Vec<&'a Track>
        ) {
            match multitrack_subdir {
                MultitrackSubdir::Group(track_group) => {
                    for dir in &track_group.dirs {
                        recursively_append(dir, tracks);
                    }
                }
                MultitrackSubdir::Invalid(_) => (),
                MultitrackSubdir::Track(track) => {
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

    /// Returns all tracks on the multitrack as atomically counted references
    /// (freely movable and cloneable across threads), in no particular
    /// order.
    pub fn tracks_unsorted_arc(&self) -> Vec<Arc<Track>> {
        fn recursively_append<'a>(
            multitrack_subdir: &'a MultitrackSubdir,
            tracks: &mut Vec<Arc<Track>>
        ) {
            match multitrack_subdir {
                MultitrackSubdir::Group(track_group) => {
                    for dir in &track_group.dirs {
                        recursively_append(dir, tracks);
                    }
                }
                MultitrackSubdir::Invalid(_) => (),
                MultitrackSubdir::Track(track) => {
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

    /// Returns all tracks on the multitrack together with its groups,
    /// sorted by number or title
    pub fn tracks_with_groups_in_navigation_order<'a>(
        &'a self
    ) -> Vec<TrackWithGroups<'a>> {
        fn recursively_append<'a>(
            multitrack_subdir: &'a MultitrackSubdir,
            groups: Vec<&'a TrackGroup>,
            tracks_with_groups: &mut Vec<TrackWithGroups<'a>>
        ) {
            match multitrack_subdir {
                MultitrackSubdir::Group(track_group) => {
                    let mut extended_groups = groups.clone();

                    extended_groups.push(track_group);

                    for dir in &track_group.dirs {
                        recursively_append(
                            dir,
                            extended_groups.clone(),
                            tracks_with_groups
                        );
                    }
                }
                MultitrackSubdir::Invalid(_) => (),
                MultitrackSubdir::Track(track) => {
                    let track_with_group = TrackWithGroups {
                        groups,
                        track
                    };

                    tracks_with_groups.push(track_with_group);
                }
            }
        }

        let mut tracks_with_groups = Vec::new();

        for track in &self.dirless_tracks {
            let groups = Vec::new();

            let track_with_group = TrackWithGroups {
                groups,
                track
            };

            tracks_with_groups.push(track_with_group);
        }

        for dir in &self.dirs {
            let groups = Vec::new();

            recursively_append(
                dir,
                groups,
                &mut tracks_with_groups
            );
        }

        tracks_with_groups.sort_by(|a, b| {
            // TODO: Use proper icu/unicode-based collation (or for instance
            // the `caseless` crate) for sorting
            match (a.track.number(), b.track.number()) {
                (Some(a_number), Some(b_number)) => a_number.cmp(&b_number),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => a.track.title().cmp(&b.track.title())
            }
        });

        tracks_with_groups
    }

    pub fn unlisted(&self) -> bool {
        self.manifest.settings.multitrack.unlisted.is_set()
    }

    pub fn unlock_info(&self) -> Option<&String> {
        self.manifest.settings.multitrack.unlock_info
            .value()
            .or(self.manifest.settings.universal.unlock_info.value())
            .or(self.default_chains.multitrack.unlock_info.closest())
            .map(|multiline_string| &multiline_string.content)
    }

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>,
        source_path: &SourcePath
    ) -> Result<(), ffs::Error> {
        if source_path.is_direct_descendant_of(&self.source_path) {
            // Add/replace a direct descendant of the multitrack dir

            let path = context.site_dir.join(source_path.filesystem_relative());

            let multitrack_subdir_new = MultitrackSubdir::read(
                cache,
                context,
                &path,
                processing,
                self.outgoing_default_chains()
            ).unwrap();

            if let Some(multitrack_subdir) = self.dirs
                .iter_mut()
                .find(|multitrack_subdir| multitrack_subdir.source_path() == source_path)
            {
                *multitrack_subdir = multitrack_subdir_new;
            } else {
                self.dirs.push(multitrack_subdir_new);
            }
        } else {
            // Update a deeper descendant of the multitrack dir

            if let Some(multitrack_subdir) = self.dirs
                .iter_mut()
                .find(|multitrack_subdir| source_path.starts_with(multitrack_subdir.source_path()))
            {
                multitrack_subdir.update_descendant_from_filesystem(
                    cache,
                    context,
                    processing,
                    source_path
                )?;
            }
        }

        // A track filename may have changed, so we need to recompute
        // heuristics for all tracks now
        self.recompute_heuristic_filename_meta();

        Ok(())
    }

    /// Resets and reloads the manifest from the passed content string in
    /// memory only - this notably does not write the manifest file to disk.
    pub fn update_manifest_in_memory(
        &mut self,
        cache: &Mutex<Cache>,
        content: String,
        context: &Context
    ) {
        self.manifest = Manifest::new(MultitrackManifest::new());

        self.apply_manifest(
            cache,
            content.clone(),
            context
        );
    }

    /// Generates a version of the manifest that replaces the given
    /// unrecognized setting with new content, then reloads the manifest from
    /// it - this notably does not write the manifest file to disk.
    pub fn update_unrecognized_setting(
        &mut self,
        cache: &Mutex<Cache>,
        content: &str,
        context: &Context,
        index: usize
    ) {
        let altered_manifest = self.manifest.generate_with_altered_unrecognized_setting(
            content,
            index
        );

        self.manifest = Manifest::new(MultitrackManifest::new());

        self.apply_manifest(
            cache,
            altered_manifest,
            context
        );
    }

    pub fn updated(&self) -> Option<DateTime<Utc>> {
        self.manifest.settings.multitrack.updated.value().copied()
    }

    /// Writes the manifest to disk using the latest loaded (or re-generated)
    /// content of the manifest
    pub fn write_manifest_to_disk(
        &self,
        context: &Context
    ) -> Result<(), ffs::Error> {
        let manifest_path = self.manifest_path(context);

        self.manifest.write_to_disk(&manifest_path)
    }
}

impl Presentation {
    pub fn key(&self) -> &'static str {
        match self {
            Presentation::Album => "album",
            Presentation::Podcast => "podcast"
        }
    }
}

impl Default for Presentation {
    fn default() -> Presentation {
        Presentation::Album
    }
}

impl TryFrom<&str> for Presentation {
    type Error = ();

    fn try_from(key: &str) -> Result<Presentation, ()> {
        match key {
            "album" => Ok(Presentation::Album),
            "podcast" => Ok(Presentation::Podcast),
            _ => Err(())
        }
    }
}
