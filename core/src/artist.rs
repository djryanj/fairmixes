// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use log::info;

use faircamp_util::ffs;

use crate::{
    Cache,
    Context,
    DerivedScope,
    Error,
    FairDir,
    Feeds,
    IdleSubdir,
    ImageView,
    Link,
    Manifest,
    Permalink,
    PlatformIntegration,
    PodcastCategory,
    Processing,
    Reporter,
    Scope,
    SiteCheck,
    SourcePath,
    Theme,
    ThemeFont,
    ThemeMode,
    ThemePaint,
    UnrecognizedSettingError,
    UpdateError,
    Waveforms
};

mod artist_defaults;
mod artist_settings;
mod proc_artist;

pub use artist_defaults::{ArtistDefaultChains, ArtistDefaults};
pub use artist_settings::ArtistSettings;
pub use proc_artist::{
    ProcArtist,
    ProcArtistImage,
    ProcArtistImageAsset
};

#[derive(Clone, Debug)]
pub struct Artist {
    pub automatic_image: Option<ImageView>,
    pub default_chains: ArtistDefaultChains,
    pub dir_errors: Vec<String>,
    pub dirs: Vec<IdleSubdir>,
    pub manifest: Manifest<ArtistSettings>,
    /// Relative path of the artist directory in the site directory
    /// (for instance used to augment permalink conflict errors with
    /// additional info for resolving the conflict).
    pub source_path: SourcePath
}

impl Artist {
    /// If an artist is found on a release/track under one of their aliases,
    /// their alias name on that release/track stays unaltered, but the
    /// artist is, and remains, mapped to that release/track throughout.
    pub fn aliases(&self) -> Vec<String> {
        self.manifest.settings.aliases.last_value_cloned()
            .unwrap_or(Vec::new())
    }

    pub fn aliases_ref(&self) -> Vec<&String> {
        self.manifest.settings.aliases.value()
            .map(|vec| vec.iter().collect())
            .unwrap_or(Vec::new())
    }

    fn apply_manifest(
        &mut self,
        cache: &Mutex<Cache>,
        content: String,
        context: &Context
    ) {
        if let Ok(document) = self.manifest.read(content) {
            let allowed_scopes = [
                DerivedScope::explicit(Scope::Artist),
                DerivedScope::implicit(Scope::Artist)
            ];

            let dir = context.site_dir.join(self.source_path.filesystem_relative());

            for element in document.elements() {
                let scoped_key = element.key();

                let (key, scope) = DerivedScope::extract(scoped_key, Scope::Artist);

                let result = match *scope {
                    Scope::Artist => {
                        self.manifest.settings.read(
                            cache,
                            context,
                            &dir,
                            element,
                            scope.explicit,
                            key
                        )
                    }
                    Scope::Catalog |
                    Scope::Site |
                    Scope::Multitrack |
                    Scope::Track |
                    Scope::Universal => {
                        let error = UnrecognizedSettingError::bad_scope(allowed_scopes.to_vec());
                        Err(error)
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

    pub fn check(&self, site_check: &mut SiteCheck) {
        for dir_error in &self.dir_errors {
            let error = Error::with_source_path(self.source_path.clone(), dir_error);
            site_check.error(error);
        }

        self.manifest.check(
            site_check,
            &self.source_path.join_file("artist.eno")
        );
    }

    pub fn copy_link(&self) -> bool {
        self.manifest.settings.copy_link
            .value()
            .or(self.default_chains.copy_link.closest())
            .map(|enabled_bool| enabled_bool.into())
            .unwrap_or(true)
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

    pub fn local_error_count(&self) -> usize {
        let mut count = 0;
        count += self.dir_errors.len();
        self.manifest.count_errors(&mut count);
        count
    }

    /// This is only set when the external_page option is specified in the
    /// artist manifest. Its presence indicates that we don't generate
    /// an internal artist page, but instead link to the artist on
    /// an external page.
    pub fn external_page(&self) -> Option<&String> {
        self.manifest.settings.external_page
            .value()
            .map(|external_url| external_url.as_string())
    }

    /// If an artist is found on a release/track under one of their false
    /// aliases, their false alias on that release/track is replaced with
    /// their regular artist name during preprocessing/building (and consequently
    /// the artist is, and remains, mapped to that release/track throughout.
    /// Note that multiple artists can replace a single, shared false alias,
    /// for instance: "Alice feat. Bob" can be a false alias for both Alice and
    /// Bob, turning one false release/track artist ("Alice feat. Bob") into
    /// two ("Alice", "Bob").
    pub fn false_aliases(&self) -> Vec<String> {
        self.manifest.settings.false_aliases.last_value_cloned()
            .unwrap_or(Vec::new())
    }

    pub fn false_aliases_ref(&self) -> Vec<&String> {
        self.manifest.settings.false_aliases.value()
            .map(|vec| vec.iter().collect())
            .unwrap_or(Vec::new())
    }

    pub fn feeds(&self) -> Feeds {
        self.manifest.settings.feeds
            .value()
            .or(self.default_chains.feeds.closest())
            .cloned()
            .unwrap_or(Feeds::default())
    }

    pub fn homepage(&self) -> bool {
        self.manifest.settings.homepage.is_set() || false
    }

    pub fn image(&self) -> Option<&ImageView> {
        self.manifest.settings.image
            .value()
            .map(|image_reference| &image_reference.image_view)
            .or_else(|| {
                self.automatic_image
                    .as_ref()
                    .map(|image_view| image_view.into())
            })
    }

    pub fn image_description(&self) -> Option<&String> {
        self.manifest.settings.image_description
            .value()
            .map(|image_description| image_description.content())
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

    /// Whether an m3u playlist should be generated and provided for the
    /// artist
    pub fn m3u(&self) -> bool {
        self.manifest.settings.m3u
            .value()
            .or(self.default_chains.m3u.closest())
            .map(|enabled_bool| enabled_bool.into())
            .unwrap_or(false)
    }

    pub fn more(&self) -> Option<&String> {
        self.manifest.settings.more.value()
            .map(|multiline_string| &multiline_string.content)
    }

    /// Optional override label for the button that (by default) says "More" on the
    /// artist page and points to additional long-form content for the artist.
    pub fn more_label(&self) -> Option<&String> {
        self.manifest.settings.more_label
            .value()
            .or(self.default_chains.more_label.closest())
    }

    pub fn new(
        default_chains: ArtistDefaultChains,
        source_path: SourcePath
    ) -> Artist {
        let manifest = Manifest::new(ArtistSettings::new());

        Artist {
            automatic_image: None,
            default_chains,
            dir_errors: Vec::new(),
            dirs: Vec::new(),
            manifest,
            source_path
        }
    }

    pub fn name(&self) -> &str {
        match self.manifest.settings.name.value() {
            Some(name) => name,
            None => self.source_path.final_dir_unchecked()
        }
    }

    pub fn offline(&self) -> bool {
        self.manifest.settings.offline.is_set() || false
    }

    /// Returns either the manually specified permalink from the manifest, or
    /// a permalink dynamically generated from the name
    pub fn permalink(&self) -> Permalink {
        if let Some(permalink) = self.manifest.settings.permalink.value() {
            return permalink.clone();
        }

        Permalink::generate(&self.name())
    }

    pub fn pick_automatic_image(paths: &[PathBuf]) -> Option<&Path> {
        struct Candidate<'a> {
            path: &'a Path,
            rank: usize
        }

        let mut candidate_option: Option<Candidate> = None;

        for path in paths {
            let file_stem = path.file_stem().unwrap();

            let rank = if file_stem.eq_ignore_ascii_case("artist") {
                1
            } else if file_stem.eq_ignore_ascii_case("image") {
                2
            } else if file_stem.eq_ignore_ascii_case("cover") {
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
        self.manifest.settings.platform_integration
            .value()
            .or(self.default_chains.platform_integration.closest())
            .copied()
            .unwrap_or_default()
    }

    pub fn podcast_categories(&self) -> &[PodcastCategory] {
        self.manifest.settings.podcast.categories
            .value()
            .or(self.default_chains.podcast.categories.closest())
            .map(|vec| vec.as_slice())
            .unwrap_or(&[])
    }

    pub fn podcast_explicit(&self) -> bool {
        self.manifest.settings.podcast.explicit
            .value()
            .or(self.default_chains.podcast.explicit.closest())
            .map(|yes_bool| yes_bool.into())
            .unwrap_or(false)
    }

    pub fn published(&self) -> Option<DateTime<Utc>> {
        self.manifest.settings.published.value().copied()
    }

    pub fn read_dir<R: Reporter>(
        artist_default_chains: ArtistDefaultChains,
        cache: &Mutex<Cache>,
        context: &Context,
        fair_dir: FairDir,
        processing: &Processing<R>
    ) -> Result<Arc<Artist>, ffs::Error> {
        let source_path = fair_dir.source_path(context);

        let mut artist = Artist::new(
            artist_default_chains,
            source_path.clone()
        );

        if !fair_dir.audio_files.is_empty() {
            let error = format!("Audio files were encountered in the artist directory '{}' but will be ignored - if you meant to create a release, move these audio files to a separate directory", fair_dir.path.display());
            artist.dir_errors.push(error);
        }

        let artist_manifest = fair_dir.artist_manifest.as_ref().unwrap();

        info!("Reading artist manifest {}", artist_manifest.display());

        let manifest_content = ffs::read_to_string(artist_manifest)?;

        artist.apply_manifest(
            cache,
            manifest_content,
            context
        );

        if !fair_dir.image_files.is_empty() {
            if let Some(image_path) = Artist::pick_automatic_image(&fair_dir.image_files) {
                let path_relative_to_site_dir = PathBuf::from(source_path.filesystem_relative())
                    .join(image_path);

                info!("Reading image {}", path_relative_to_site_dir.display());

                let image_view = cache.lock().unwrap()
                    .get_or_create_image_view(context, &path_relative_to_site_dir);

                artist.automatic_image = Some(image_view);
            }
        }

        for dir_path in &fair_dir.dirs {
            let idle_subdir = IdleSubdir::read(
                context,
                dir_path,
                processing
            )?;

            artist.dirs.push(idle_subdir);
        }

        Ok(Arc::new(artist))
    }

    pub fn synopsis(&self) -> Option<&String> {
        self.manifest.settings.synopsis.value()
            .map(|multiline_string| &multiline_string.content)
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

    pub fn unlisted(&self) -> bool {
        self.manifest.settings.unlisted.is_set() || false
    }

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        context: &Context,
        processing: &Processing<R>,
        source_path: &SourcePath
    ) -> Result<(), ffs::Error> {
        if source_path.is_direct_descendant_of(&self.source_path) {
            // Add/replace a direct descendant of the artist dir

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
            // Update a deeper descendant of the artist dir
            if let Some(idle_subdir) = self.dirs
                .iter_mut()
                .find(|idle_subdir| source_path.starts_with(idle_subdir.source_path()))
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

    pub fn manifest_path(&self, context: &Context) -> PathBuf {
        context.site_dir
            .join(self.source_path.filesystem_relative())
            .join("artist.eno")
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

    /// Resets and reloads the manifest from the passed content string in
    /// memory only - this notably does not write the manifest file to disk.
    pub fn update_manifest_in_memory(
        &mut self,
        cache: &Mutex<Cache>,
        content: String,
        context: &Context
    ) {
        self.manifest = Manifest::new(ArtistSettings::new());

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

        self.manifest = Manifest::new(ArtistSettings::new());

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
