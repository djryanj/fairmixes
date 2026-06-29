// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Ordering;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, NaiveDate, Utc};
use log::info;

use faircamp_util::CloneableMutex;
use faircamp_util::ffs;

use crate::{
    Asc,
    AudioView,
    Cache,
    Comparison,
    Context,
    CoverGenerator,
    DerivedScope,
    Desc,
    DownloadAccess,
    DownloadFormat,
    DownloadLink,
    Error,
    Extra,
    ExtraDownloads,
    FairDir,
    FileMeta,
    HeuristicFilenameMeta,
    IdleSubdir,
    ImageView,
    Link,
    Manifest,
    Multitrack,
    Permalink,
    PlatformIntegration,
    Price,
    Processing,
    Reporter,
    Retag,
    Scope,
    Site,
    SiteCheck,
    SortDirection,
    SourcePath,
    StreamingQuality,
    TagAgenda,
    TagMode,
    Theme,
    ThemeFont,
    ThemeMode,
    ThemePaint,
    TrackNumbering,
    UnrecognizedSettingError,
    UpdateError,
    Waveforms
};

mod proc_track;
mod track_defaults;
mod track_settings;

pub use proc_track::{
    ProcTrack,
    ProcTrackNumber,
    ProcTrackOrder,
    ProcTrackWithMultitrackContext
};
pub use track_defaults::{TrackDefaultChains, TrackDefaults};
pub use track_settings::TrackSettings;

#[derive(Clone, Debug)]
pub struct Track {
    /// A cache-backed handle on the actual audio file, which might be None if
    /// it's a track without audio file (e.g. an in progress or track preview
    /// page)
    pub audio_view: Option<AudioView>,
    pub automatic_cover: Option<ImageView>,
    pub default_chains: TrackDefaultChains,
    pub dir_errors: Vec<String>,
    pub dirless: bool,
    pub dirs: Vec<IdleSubdir>,
    pub extras: Vec<Extra>,
    // TODO: Performance-wise it's not ideal that this is solved through a
    // mutex, maybe consider a better (global) solution. This will be tricky
    // though! We could think about removing the entire Arc<...>
    // encapsulation inside the site tree, instead making the entire site
    // tree one big Mutex<Arc<...>> contained structure (which changes
    // everything, who knows what implications this might have). As a
    // collateral this could make it easier to handle the artist replacement
    // (with aliases) at runtime.
    pub heuristic_filename_meta: CloneableMutex<Option<HeuristicFilenameMeta>>,
    pub manifest: Manifest<TrackSettings>,
    /// Relative path of the track audio file (for "dirless" tracks that
    /// reside directly in the multitrack directory), or otherwise the track
    /// directory in the site directory (for instance used to augment
    /// permalink conflict errors with additional info for resolving the
    /// conflict).
    pub source_path: SourcePath
}

impl Track {
    fn apply_manifest(
        &mut self,
        cache: &Mutex<Cache>,
        content: String,
        context: &Context,
    ) {
        if let Ok(document) = self.manifest.read(content) {
            let allowed_scopes = [
                DerivedScope::explicit(Scope::Track),
                DerivedScope::implicit(Scope::Track)
            ];

            let dir = context.site_dir.join(self.source_path.filesystem_relative());

            for element in document.elements() {
                let scoped_key = element.key();

                let (key, scope) = DerivedScope::extract(scoped_key, Scope::Track);

                let result = match *scope {
                    Scope::Artist |
                    Scope::Catalog |
                    Scope::Site |
                    Scope::Multitrack |
                    Scope::Universal => {
                        let error = UnrecognizedSettingError::bad_scope(allowed_scopes.to_vec());
                        Err(error)
                    }
                    Scope::Track => {
                        self.manifest.settings.read(
                            cache,
                            context,
                            &dir,
                            element,
                            scope.explicit,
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

    /// Returns the artists for this track, either as explicitly overriden in
    /// manifests, or based on tag metadata, factoring in false aliases
    /// specified for artists at the catalog level.
    pub fn artists(&self, site: &Site) -> Vec<String> {
        // If the artists were overridden in the track manifest or through a
        // default in a parent manifest, use this as first choice
        if let Some(artists_from_manifest) = self.manifest.settings.artists
            .value()
            .or(self.default_chains.artists.closest())
        {
            return artists_from_manifest.clone();
        }

        // If an audio file is available, use the artist tag(s) from it as
        // second choice, replacing false aliases with their actual names
        if let Some(audio_view) = &self.audio_view {
            let artists_from_tags = audio_view.tag_meta.artists();
            return site.dealias_artists(artists_from_tags);
        }

        Vec::new()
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
            &self.source_path.join_file("track.eno")
        );

        // Warning about payment info being missing when paycurtain is enabled
        if matches!(self.download_access(), DownloadAccess::Paycurtain) {
            if self.payment_info().is_none() {
                let title = self.title();
                let message = format!("No payment info specified for track '{title}', no purchase/download option will be displayed for this track.");
                site_check.warning(message);
            }
        }
    }

    pub fn cmp_file_name(
        a: &Track,
        b: &Track,
        direction: SortDirection
    ) -> Ordering {
        let ordering = a.file_name().cmp(&b.file_name());
        direction.orient(ordering)
    }

    /// Tracks without track number are sorted to the bottom, regardless of
    /// sort direction, title sort is applied as a fallback to stabilize
    /// order.
    pub fn cmp_number_then_title(
        a: &Track,
        b: &Track,
        direction: SortDirection
    ) -> Ordering {
        match (a.number(), b.number()) {
            (Some(a_number), Some(b_number)) => {
                let ordering = a_number.cmp(&b_number);
                direction.orient(ordering)
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Track::cmp_title(a, b, direction)
        }
    }

    /// Tracks without publication date/time are sorted to the bottom,
    /// regardless of sort direction, title sort is applied as a fallback to
    /// stabilize order.
    pub fn cmp_published_then_title(
        a: &Track,
        b: &Track,
        direction: SortDirection
    ) -> Ordering {
        match (a.published(), b.published()) {
            (Some(a_published), Some(b_published)) => {
                let ordering = a_published.cmp(&b_published);
                direction.orient(ordering)
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Track::cmp_title(a, b, direction)
        }
    }

    /// Tracks without release date are sorted to the bottom, regardless of
    /// sort direction, title sort is applied as a fallback to stabilize
    /// order.
    pub fn cmp_released_then_title(
        a: &Track,
        b: &Track,
        direction: SortDirection
    ) -> Ordering {
        match (a.released(), b.released()) {
            (Some(a_released), Some(b_released)) => {
                let ordering = a_released.cmp(&b_released);
                direction.orient(ordering)
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Track::cmp_title(a, b, direction)
        }
    }

    pub fn cmp_source_path(
        a: &Track,
        b: &Track,
        direction: SortDirection
    ) -> Ordering {
        let ordering = a.source_path.cmp(&b.source_path);
        direction.orient(ordering)
    }

    pub fn cmp_title(
        a: &Track,
        b: &Track,
        direction: SortDirection
    ) -> Ordering {
        let ordering = a.title().cmp(&b.title());
        direction.orient(ordering)
    }

    /// Tracks without update or publication date/time are sorted to the
    /// bottom, regardless of sort direction, title sort is applied as a
    /// fallback to stabilize order.
    pub fn cmp_updated_or_published_then_title(
        a: &Track,
        b: &Track,
        direction: SortDirection
    ) -> Ordering {
        let a_date_criterion = a.updated().or(a.published());
        let b_date_criterion = b.updated().or(b.published());

        match (a_date_criterion, b_date_criterion) {
            (Some(a_date_criterion), Some(b_date_criterion)) => {
                let ordering = a_date_criterion.cmp(&b_date_criterion);
                direction.orient(ordering)
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Track::cmp_title(a, b, direction)
        }
    }

    pub fn copy_link(&self) -> bool {
        self.manifest.settings.copy_link
            .value()
            .or(self.default_chains.copy_link.closest())
            .map(|enabled_bool| enabled_bool.into())
            .unwrap_or(true)
    }

    pub fn cover(&self) -> Option<&ImageView> {
        self.manifest.settings.cover
            .value()
            .map(|image_reference| &image_reference.image_view)
            .or_else(|| {
                self.automatic_cover
                    .as_ref()
                    .map(|image_view| image_view)
            })
    }

    pub fn cover_description(&self) -> Option<&String> {
        self.manifest.settings.cover_description
            .value()
            .map(|image_description| image_description.content())
    }

    pub fn dir_name(&self) -> &str {
        self.source_path.final_dir_unchecked()
    }

    pub fn discoverable(&self) -> bool {
        self.manifest.settings.discoverable
            .value()
            .or(self.default_chains.discoverable.closest())
            .map(|yes_bool| yes_bool.into())
            .unwrap_or(true)
    }

    pub fn download_access(&self) -> DownloadAccess {
        self.manifest.settings.download_access
            .value()
            .copied()
            .or(self.default_chains.download_access.closest().copied())
            .unwrap_or(DownloadAccess::Free)
    }

    pub fn download_codes(&self) -> &[String] {
        self.manifest.settings.download_codes
            .value()
            .or(self.default_chains.download_codes.closest())
            .map(|vec| vec.as_slice())
            .unwrap_or(&[])
    }

    pub fn download_formats(&self) -> &[DownloadFormat] {
        self.manifest.settings.download_formats
            .value()
            .or(self.default_chains.download_formats.closest())
            .map(|download_formats| download_formats.as_slice())
            .unwrap_or(&[])
    }

    pub fn download_links(&self) -> &[DownloadLink] {
        self.manifest.settings.download_links
            .value()
            .or(self.default_chains.download_links.closest())
            .map(|vec| vec.as_slice())
            .unwrap_or(&[])
    }

    pub fn embedding(&self) -> bool {
        self.manifest.settings.embedding
            .value()
            .or(self.default_chains.embedding.closest())
            .map(|enabled_bool| enabled_bool.into())
            .unwrap_or(false)
    }

    /// This is only set when the external_page option is specified in the
    /// track manifest. Its presence indicates that we don't generate
    /// an internal track page, but instead link to the track on
    /// an external page.
    pub fn external_page(&self) -> Option<&String> {
        self.manifest.settings.external_page
            .value()
            .map(|external_url| external_url.as_string())
    }

    pub fn extra_downloads(&self) -> ExtraDownloads {
        self.manifest.settings.extra_downloads
            .value()
            .or(self.default_chains.extra_downloads.closest())
            .copied()
            .unwrap_or(ExtraDownloads::default())
    }

    /// Optional custom label for any additional files that are supplied
    /// alongside the track. This affects both the folder name used for
    /// extras inside of download archives, as well as the labelling on the
    /// website for these files. By default it's "Extras".
    pub fn extras_label(&self) -> Option<&String> {
        self.manifest.settings.extras_label
            .value()
            .or(self.default_chains.extras_label.closest())
            .map(|filesystem_safe_string| &**filesystem_safe_string)
    }

    pub fn file_name(&self) -> &str {
        if let Some(audio_view) = &self.audio_view {
            // Take the audio file name
            audio_view.file_meta.path
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap()
        } else {
            // Take the track directory name.
            // Note that a track's source directory can also be a
            // release directory, but in that case an audio file must
            // exist, and then we'd never enter in this branch
            // because the audio file name is picked first.
            self.source_path.final_dir_unchecked()
        }
    }

    pub fn homepage(&self) -> bool {
        self.manifest.settings.homepage.is_set()
    }

    pub fn links(&self) -> &[Link] {
        self.manifest.settings.links
            .value()
            .map(|vec| vec.as_slice())
            .unwrap_or(&[])
    }

    pub fn local_page(&self) -> bool {
        self.manifest.settings.local_page
            .value()
            .or(self.default_chains.local_page.closest())
            .map(|yes_bool| yes_bool.into())
            .unwrap_or(true)
    }

    pub fn local_error_count(&self) -> usize {
        let mut count = 0;
        count += self.dir_errors.len();
        self.manifest.count_errors(&mut count);
        count
    }

    pub fn manifest_path(&self, context: &Context) -> PathBuf {
        context.site_dir
            .join(self.source_path.filesystem_relative())
            .join("track.eno")
    }

    pub fn more(&self) -> Option<&String> {
        self.manifest.settings.more.value()
            .map(|multiline_string| &multiline_string.content)
    }

    /// Optional custom label for the button that (by default) says "More" on the
    /// track page and points to additional long-form content for the track.
    /// For tracks this label is also displayed in the track list on a multitrack page.
    pub fn more_label(&self) -> Option<&String> {
        self.manifest.settings.more_label
            .value()
            .or(self.default_chains.more_label.closest())
    }

    pub fn new(
        default_chains: TrackDefaultChains,
        dirless: bool,
        source_path: SourcePath
    ) -> Track {
        let manifest = Manifest::new(TrackSettings::new());

        Track {
            audio_view: None,
            automatic_cover: None,
            default_chains,
            dir_errors: Vec::new(),
            dirless,
            dirs: Vec::new(),
            extras: Vec::new(),
            heuristic_filename_meta: CloneableMutex::new(None),
            manifest,
            source_path
        }
    }

    /// Returns the track number by checking in three different places in
    /// order (manifest, audio file tags, audio filename).
    pub fn number(&self) -> Option<u32> {
        // If the manifest specifies/overrides the track number, use that first
        if let Some(number) = self.manifest.settings.number.value() {
            return Some(*number);
        }

        // If the tags specify a track number, use that as second choice
        if let Some(audio_view) = &self.audio_view {
            if let Some(number_from_tags) = audio_view.tag_meta.number() {
                return Some(*number_from_tags);
            }
        }

        // If the filename contains a heuristically determined track number, use that as third choice
        if let Some(heuristic_filename_meta) = &*self.heuristic_filename_meta.lock().unwrap() {
            return Some(heuristic_filename_meta.number);
        }

        None
    }

    pub fn numbering(&self) -> TrackNumbering {
        self.manifest.settings.numbering
            .value()
            .or(self.default_chains.numbering.closest())
            .copied()
            .unwrap_or(TrackNumbering::default())
    }

    pub fn offline(&self) -> bool {
        self.manifest.settings.offline.is_set()
    }

    pub fn payment_info(&self) -> Option<&String> {
        self.manifest.settings.payment_info
            .value()
            .or(self.default_chains.payment_info.closest())
            .map(|multiline_string| &multiline_string.content)
    }

    /// Returns either the manually specified permalink from the manifest, or
    /// a permalink dynamically generated from the track title and, if
    /// available, multitrack permalink (the latter serving to greatly decrease
    /// the potential for conflicts in generated permalinks).
    pub fn permalink(&self, multitrack: Option<&Multitrack>) -> Permalink {
        if let Some(permalink) = self.manifest.settings.permalink.value() {
            return permalink.clone();
        }

        let track_permalink = Permalink::generate(&self.title());

        match multitrack {
            Some(multitrack) => multitrack.permalink().extend(track_permalink),
            None => track_permalink
        }
    }

    pub fn platform_integration(&self) -> PlatformIntegration {
        self.manifest.settings.platform_integration
            .value()
            .or(self.default_chains.platform_integration.closest())
            .copied()
            .unwrap_or_default()
    }

    pub fn podcast_explicit(&self) -> bool {
        self.manifest.settings.podcast_explicit
            .value()
            .or(self.default_chains.podcast_explicit.closest())
            .map(|yes_bool| yes_bool.into())
            .unwrap_or(false)
    }

    pub fn price(&self) -> Price {
        self.manifest.settings.price
            .value()
            .or(self.default_chains.price.closest())
            .cloned()
            .unwrap_or(Price::default())
    }

    pub fn public(&self) -> bool {
        !self.offline() && !self.unlisted()
    }

    pub fn published(&self) -> Option<DateTime<Utc>> {
        self.manifest.settings.published.value().copied()
    }

    pub fn read_track_dir<R: Reporter>(
        cache: &Mutex<Cache>,
        context: &Context,
        default_chains: TrackDefaultChains,
        fair_dir: FairDir,
        processing: &Processing<R>
    ) -> Result<Arc<Track>, ffs::Error> {
        let source_path = fair_dir.source_path(context);

        let mut track = Track::new(
            default_chains,
            false,
            source_path.clone()
        );

        if let Some(track_manifest) = &fair_dir.track_manifest {
            info!("Reading track manifest {}", track_manifest.display());

            let manifest_content = ffs::read_to_string(track_manifest)?;

            track.apply_manifest(
                cache,
                manifest_content,
                context
            );
        }

        if fair_dir.audio_files.len() > 1 {
            let track_dir = source_path.filesystem_relative();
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

                track.dir_errors.push(error);
            }

            let mut lossless_errors = Vec::new();

            for download_format in track.download_formats() {
                if download_format.is_lossless(audio_view.format_family) &&
                    !audio_view.format_family.is_lossless()
                {
                    let path_display = audio_view.file_meta.path.display();
                    let error = format!("Track {path_display} comes from a lossy source format, offering it in a lossless download format is somewhat wasteful and misleading to those who will download it.");
                    lossless_errors.push(error);
                }
            }

            if !lossless_errors.is_empty() {
                track.dir_errors.append(&mut lossless_errors);
            }

            track.audio_view = Some(audio_view);

        }

        // Process bare image paths into ImageRc representations
        let images: Vec<ImageView> = fair_dir.image_files
            .iter()
            .map(|image_path| {
                let path_relative_to_site_dir = image_path.strip_prefix(&context.site_dir).unwrap();

                // TODO: Here and elsewhere reconsider if we *really* need
                // these log entries at all. These are very basic procedures
                // in the whole process and logging at these points has been
                // needed next to never (and can still be added on specific
                // ocassions).
                info!("Reading image {}", path_relative_to_site_dir.display());

                cache.lock().unwrap().get_or_create_image_view(context, path_relative_to_site_dir)
            })
            .collect();

        if !track.manifest.settings.cover.is_set() && !fair_dir.image_files.is_empty() {
            if let Some(image_path) = Multitrack::pick_automatic_cover(&fair_dir.image_files) {
                let path_relative_to_site_dir = PathBuf::from(source_path.filesystem_relative())
                    .join(image_path);

                info!("Reading cover {}", path_relative_to_site_dir.display());

                let image_view = cache.lock().unwrap()
                    .get_or_create_image_view(context, &path_relative_to_site_dir);

                track.automatic_cover = Some(image_view);
            }
        }

        let mut extras = Vec::new();
        for image in images {
            // If the image we're iterating is the cover image for this track
            // we don't include it as an extra (as it would be redundant).
            if let Some(described_image) = track.manifest.settings.cover.value() {
                if image.file_meta.path == described_image.file_meta.path {
                    continue
                }
            } else if let Some(automatic_image) = &track.automatic_cover {
                if image.file_meta.path == automatic_image.file_meta.path {
                    continue
                }
            }

            let extra = Extra::new(image.file_meta.clone());
            extras.push(extra);
        }

        for extra_path in fair_dir.extra_files {
            let path_relative_to_site_dir = extra_path.strip_prefix(&context.site_dir).unwrap();
            let file_meta = FileMeta::new(context, path_relative_to_site_dir);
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
        self.manifest.settings.released.value().copied()
    }

    pub fn speed_controls(&self) -> bool {
        self.manifest.settings.speed_controls
            .value()
            .or(self.default_chains.speed_controls.closest())
            .map(|enabled_bool| enabled_bool.into())
            .unwrap_or(false)
    }

    pub fn streamable(&self) -> bool {
        self.manifest.settings.streamable
            .value()
            .or(self.default_chains.streamable.closest())
            .map(|yes_bool| yes_bool.into())
            .unwrap_or(true)
    }

    pub fn streaming_quality(&self) -> StreamingQuality {
        self.manifest.settings.streaming_quality
            .value()
            .or(self.default_chains.streaming_quality.closest())
            .copied()
            .unwrap_or(StreamingQuality::default())
    }

    pub fn synopsis(&self) -> Option<&String> {
        self.manifest.settings.synopsis.value()
            .map(|multiline_string| &multiline_string.content)
    }

    /// Describes if/how audio file tags (metadata) should be written to the
    /// processed audio assets (e.g. copying original tags, removing all tags,
    /// or some other specified behavior).
    pub fn tags(&self) -> TagAgenda {
        let mode = self.manifest.settings.tags.mode
            .value()
            .or(self.default_chains.tags.mode.closest())
            .cloned()
            .unwrap_or(TagMode::default());

        match mode {
            TagMode::Copy => TagAgenda::Copy,
            TagMode::Retag => {
                let album = self.manifest.settings.tags.album
                    .value()
                    .or(self.default_chains.tags.album.closest())
                    .cloned()
                    .unwrap_or(Retag::Auto);

                let album_artist = self.manifest.settings.tags.album_artist
                    .value()
                    .or(self.default_chains.tags.album_artist.closest())
                    .cloned()
                    .unwrap_or(Retag::Auto);

                let artist = self.manifest.settings.tags.artist
                    .value()
                    .or(self.default_chains.tags.artist.closest())
                    .cloned()
                    .unwrap_or(Retag::Auto);

                let image = self.manifest.settings.tags.image
                    .value()
                    .or(self.default_chains.tags.image.closest())
                    .cloned()
                    .unwrap_or(Retag::Omit);

                let title = self.manifest.settings.tags.title
                    .value()
                    .or(self.default_chains.tags.title.closest())
                    .cloned()
                    .unwrap_or(Retag::Auto);

                let track = self.manifest.settings.tags.track
                    .value()
                    .or(self.default_chains.tags.track.closest())
                    .cloned()
                    .unwrap_or(Retag::Auto);

                TagAgenda::Retag {
                    album,
                    album_artist,
                    artist,
                    image,
                    title,
                    track
                }
            }
            TagMode::Untag => TagAgenda::Untag
        }
    }

    pub fn theme(&self) -> Theme {
        let cover_generator = self.manifest.settings.theme.cover_generator
            .value()
            .or(self.default_chains.theme.cover_generator.closest())
            .copied()
            .unwrap_or_default();

        let dark = self.manifest.settings.theme.dark
            .value()
            .or(self.default_chains.theme.dark.closest())
            .cloned()
            .unwrap_or(ThemePaint::new());

        let font = self.manifest.settings.theme.font
            .value()
            .or(self.default_chains.theme.font.closest())
            .copied()
            .unwrap_or(ThemeFont::default());

        let light = self.manifest.settings.theme.light
            .value()
            .or(self.default_chains.theme.light.closest())
            .cloned()
            .unwrap_or(ThemePaint::new());

        let mode = self.manifest.settings.theme.mode
            .value()
            .or(self.default_chains.theme.mode.closest())
            .copied()
            .unwrap_or(ThemeMode::Adaptive);

        let round_corners = self.manifest.settings.theme.round_corners
            .value()
            .or(self.default_chains.theme.round_corners.closest())
            .map(|enabled_bool| enabled_bool.into())
            .unwrap_or(false);

        let waveforms = self.manifest.settings.theme.waveforms
            .value()
            .or(self.default_chains.theme.waveforms.closest())
            .copied()
            .unwrap_or(Waveforms::Relative);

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
        self.manifest.settings.theme.cover_generator
            .value()
            .or(self.default_chains.theme.cover_generator.closest())
            .copied()
            .unwrap_or_default()
    }

    /// An explicit title coming from the manifest, but this can also be
    /// missing and instead be given by audio file metadata, or the audio
    /// file name itself (either as heuristic audio meta or taking the raw
    /// file name).
    pub fn title(&self) -> String {
        match &self.manifest.settings.title.value() {
            Some(title) => title.as_str().to_string(),
            None => {
                if let Some(title_from_tag) = self.audio_view
                    .as_ref()
                    .and_then(|audio_view| {
                        audio_view.tag_meta.title().clone()
                    })
                {
                    // Take the title from tag meta (first choice)
                    title_from_tag
                } else if let Some(heuristic_filename_meta) = &*self.heuristic_filename_meta.lock().unwrap() {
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
                    self.source_path.final_dir_unchecked().to_string()
                }
            }
        }
    }

    /// Returns a comparison function and sort direction according to the
    /// passed [ProcTrackOrder]
    pub fn track_order_comparison_and_direction(
        order: ProcTrackOrder
    ) -> (Comparison<Track>, SortDirection) {
        match order {
            ProcTrackOrder::FileNameAsc => (Track::cmp_file_name, Asc),
            ProcTrackOrder::FileNameDesc => (Track::cmp_file_name, Desc),
            ProcTrackOrder::PublishedAsc => (Track::cmp_published_then_title, Asc),
            ProcTrackOrder::PublishedDesc => (Track::cmp_published_then_title, Desc),
            ProcTrackOrder::ReleasedAsc => (Track::cmp_released_then_title, Asc),
            ProcTrackOrder::ReleasedDesc => (Track::cmp_released_then_title, Desc),
            ProcTrackOrder::SourcePathAsc => (Track::cmp_source_path, Asc),
            ProcTrackOrder::SourcePathDesc => (Track::cmp_source_path, Desc),
            ProcTrackOrder::TitleAsc => (Track::cmp_title, Asc),
            ProcTrackOrder::TitleDesc => (Track::cmp_title, Desc),
            ProcTrackOrder::TrackNumberAsc => (Track::cmp_number_then_title, Asc),
            ProcTrackOrder::TrackNumberDesc => (Track::cmp_number_then_title, Desc),
            ProcTrackOrder::UpdatedAsc => (Track::cmp_updated_or_published_then_title, Asc),
            ProcTrackOrder::UpdatedDesc => (Track::cmp_updated_or_published_then_title, Desc)
        }
    }

    pub fn unlisted(&self) -> bool {
        self.manifest.settings.unlisted.is_set()
    }

    pub fn unlock_info(&self) -> Option<&String> {
        self.manifest.settings.unlock_info
            .value()
            .or(self.default_chains.unlock_info.closest())
            .map(|multiline_string| &multiline_string.content)
    }

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        context: &Context,
        processing: &Processing<R>,
        source_path: &SourcePath
    )-> Result<(), ffs::Error> {
        // Tracks can reside in the multitrack directory or in their own
        // directory, but in the case of this being called, we can assume
        // that the caller made sure this is a track that can have
        // descendants, that is, it is one with its own track directory.

        if source_path.is_direct_descendant_of(&self.source_path) {
            // Add/replace a direct descendant of the track dir

            let path = context.site_dir.join(source_path.filesystem_relative());

            let idle_subdir_new = IdleSubdir::read(
                context,
                &path,
                processing
            )?;

            if let Some(idle_subdir) = self.dirs
                .iter_mut()
                .find(|idle_subdir| idle_subdir.source_path() == source_path)
            {
                *idle_subdir = idle_subdir_new;
            } else {
                self.dirs.push(idle_subdir_new);
            }
        } else {
            // Update a deeper descendant of the track dir

            if let Some(idle_subdir) = self.dirs
                .iter_mut()
                .find(|dir| source_path.starts_with(dir.source_path()))
            {
                idle_subdir.update_descendant_from_filesystem(
                    context,
                    processing,
                    source_path
                )?;
            }
        }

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
        self.manifest = Manifest::new(TrackSettings::new());

        self.apply_manifest(
            cache,
            content,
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

        self.manifest = Manifest::new(TrackSettings::new());

        self.apply_manifest(
            cache,
            altered_manifest,
            context
        );
    }

    pub fn updated(&self) -> Option<DateTime<Utc>> {
        self.manifest.settings.updated.value().copied()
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
