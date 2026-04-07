// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use indoc::{formatdoc, indoc};
use log::info;
use rayon::prelude::*;

use crate::{
    Artist,
    Cache,
    CacheOptimization,
    Catalog,
    Context,
    DerivedScope,
    Emitter,
    Error,
    FairDir,
    Favicon,
    InvalidDir,
    Locale,
    Manifest,
    Multitrack,
    MultitrackSubdir,
    Origin,
    PermalinkUsage,
    Processing,
    Reporter,
    Scope,
    SiteAsset,
    SiteDefaults,
    SiteGroup,
    SiteMetadata,
    SiteSubdir,
    SiteUrl,
    SourcePath,
    Track,
    TrackGroup,
    ValidDir
};

mod site_options;

pub use site_options::SiteOptions;

const PERMALINK_CONFLICT_RESOLUTION_HINT: &str = "In order to resolve the conflict, explicitly specify non-conflicting permalinks for all involved artists/releases through manifests using the 'permalink: example' option.";

#[derive(Clone, Debug)]
pub struct Site {
    pub dir_errors: Vec<String>,
    pub dirs: Vec<SiteSubdir>,
    // TODO: Can we drop this?
    /// Whether support artists should get their own
    /// pages and be linked to them
    pub feature_support_artists: bool,
    // TODO: Can we drop this?
    pub label_mode: bool,
    pub locale: Locale,
    pub main_artists: Vec<Arc<Artist>>,
    pub manifest: Manifest<SiteDefaults, SiteOptions>,
    pub show_support_artists: bool,
    pub unrecoverable_errors: Vec<String>,
    // TODO: Split into actual options (and move these into SiteOptions),
    // only transfer into url_salt at preprocessing or so
    //
    /// Most asset urls contain a deterministically random (=hashed) path
    /// segment. Out of the box, a static default string is used as a salt
    /// for hashing, which means that initially all urls remain stable
    /// between deployments. Faircamp's configuration allows to either
    /// override the salt manually (thereby keeping urls valid until a
    /// different salt is set), or let it be automatically randomized on each
    /// deployment, thereby invalidating all download asset urls on each
    /// deployment.
    pub url_salt: String
}

// TODO: What do we need the global scope for? Is there strong
// justification for it? Find options that justify it - e.g. OpenGraph?
// And: How is the global scope represented in the GUI? Does it
// make sense from that angle?
// Candidates:
// - copy_link
// - open_graph
// - embedding
// - m3u
// - more_label
// - speed_controls
// - streaming_quality
// - tags

pub enum ReleaseArc {
    Multitrack(Arc<Multitrack>),
    Track(Arc<Track>)
}

pub enum ReleaseRef<'a> {
    Multitrack(&'a Multitrack),
    Track(&'a Track)
}

pub enum GetAny {
    Artist(Arc<Artist>),
    Catalog(Arc<Catalog>),
    InvalidDir(Arc<InvalidDir>),
    Multitrack(Arc<Multitrack>),
    Site(Arc<Site>),
    SiteGroup(Arc<SiteGroup>),
    Track(Arc<Track>),
    TrackGroup(Arc<TrackGroup>),
    ValidDir(Arc<ValidDir>)
}

pub enum UpdateError {
    IoError(io::Error),
    InvalidManifest,
    NotFound
}

impl From<io::Error> for UpdateError {
    fn from(item: io::Error) -> UpdateError {
        UpdateError::IoError(item)
    }
}

impl Site {
    fn apply_manifest(
        &mut self,
        cache: &Mutex<Cache>,
        content: String,
        context: &Context
    ) {
        if let Ok(document) = self.manifest.read(content) {
            let dir = &context.site_dir;

            for element in document.elements() {
                let scoped_key = element.key();

                let (key, scope) = DerivedScope::extract(scoped_key, Scope::Site);

                let result = match *scope {
                    Scope::Artist => {
                        self.manifest.defaults.artist.read(
                            cache,
                            context,
                            dir,
                            &**element,
                            key
                        )
                    }
                    Scope::Catalog => {
                        self.manifest.defaults.catalog.read(
                            cache,
                            context,
                            dir,
                            &**element,
                            key
                        )
                    }
                    Scope::Global => {
                        todo!()
                    }
                    Scope::Multitrack => {
                        self.manifest.defaults.multitrack.read(
                            cache,
                            context,
                            dir,
                            &**element,
                            key
                        )
                    }
                    Scope::Site => {
                        self.manifest.locals.read(
                            cache,
                            context,
                            dir,
                            &**element,
                            scope.explicit,
                            key
                        )
                    }
                    Scope::Track => {
                        self.manifest.defaults.track.read(
                            cache,
                            context,
                            dir,
                            &**element,
                            key
                        )
                    }
                };

                if let Err(error) = result {
                    self.manifest.register_invalid(
                        &**element,
                        error,
                        key,
                        scope
                    );
                }
            }
        }
    }

    /// Returns all artists on the catalog as references (constrained to the
    /// current thread and catalog lifetime).
    pub fn artists_arc(&self) -> Vec<Arc<Artist>> {
        fn recursively_append(
            artists: &mut Vec<Arc<Artist>>,
            site_subdir: &SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(artist) => {
                    artists.push(Arc::clone(artist));
                }
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(artists, site_subdir);
                    }
                }
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) |
                SiteSubdir::Multitrack(_) |
                SiteSubdir::Track(_) => ()
            }
        }

        let mut artists = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut artists, site_subdir)
        }

        artists
    }

    /// Returns all artists on the catalog as references (constrained to the
    /// current thread and catalog lifetime).
    pub fn artists_ref<'a>(&'a self) -> Vec<&'a Artist> {
        fn recursively_append<'a>(
            artists: &mut Vec<&'a Artist>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(artist) => {
                    artists.push(artist);
                }
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(artists, site_subdir);
                    }
                }
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) |
                SiteSubdir::Multitrack(_) |
                SiteSubdir::Track(_) => ()
            }
        }

        let mut artists = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut artists, site_subdir)
        }

        artists
    }

    pub fn assets(&self) -> &[SiteAsset] {
        self.manifest.locals.assets
            .value()
            .map(|vec| vec.as_slice())
            .unwrap_or(&[])
    }

    pub fn base_url(&self) -> Option<&SiteUrl> {
        self.manifest.locals.base_url.value()
    }

    pub fn cache_optimization(&self) -> CacheOptimization {
        self.manifest.locals.cache_optimization
            .value()
            .copied()
            .unwrap_or(CacheOptimization::Default)
    }

    /// Returns all catalogs on the site as references (constrained to the
    /// current thread and site lifetime).
    pub fn catalogs_ref<'a>(&'a self) -> Vec<&'a Catalog> {
        fn recursively_append<'a>(
            catalogs: &mut Vec<&'a Catalog>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Invalid(_) |
                SiteSubdir::Multitrack(_) |
                SiteSubdir::Track(_) => (),
                SiteSubdir::Catalog(catalog) => {
                    catalogs.push(catalog);
                }
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(catalogs, site_subdir);
                    }
                }
            }
        }

        let mut catalogs = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut catalogs, site_subdir)
        }

        catalogs
    }

    pub fn clean_urls(&self) -> bool {
        self.manifest.locals.clean_urls.is_set() || true
    }

    /// Checks the names and aliases of all artists in the catalog against
    /// each other, returning errors when any two conflict with each other
    fn detect_artist_name_collisions(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        let artists = self.artists_ref();
        let mut artists_iter = artists.iter();

        // Iterate all artists
        while let Some(artist_a) = artists_iter.next() {
            // Iterate all artists that follow the already iterated artist
            for artist_b in artists_iter.clone() {
                if artist_a.name() == artist_b.name() {
                    let dir_a = &artist_a.source_path.filesystem_relative();
                    let dir_b = &artist_b.source_path.filesystem_relative();
                    let name = &artist_a.name();

                    let error = formatdoc!("
                        Two artists with the same name exist (which is not supported):

                        A) An artist in directory '{dir_a}' has the name '{name}'
                        B) An artist in directory '{dir_b}' also has the name '{name}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    errors.push(error);
                } else if artist_a.aliases_ref()
                    .into_iter()
                    .any(|alias| alias == artist_b.name())
                {
                    let dir_a = &artist_a.source_path.filesystem_relative();
                    let dir_b = &artist_b.source_path.filesystem_relative();
                    let name = &artist_b.name();

                    let error = formatdoc!("
                        An artist with the same name as another artists's alias exists (which is not supported):

                        A) An artist in directory '{dir_b}' has the name '{name}'
                        B) An artist in directory '{dir_a}' has a matching alias '{name}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    errors.push(error);
                } else if artist_b.aliases_ref()
                    .into_iter()
                    .any(|alias| alias == artist_a.name())
                {
                    let dir_a_display = &artist_a.source_path.filesystem_relative();
                    let dir_b_display = &artist_b.source_path.filesystem_relative();
                    let name = &artist_a.name();

                    let error = formatdoc!("
                        An artist with the same name as another artists's alias exists (which is not supported):

                        A) An artist in directory '{dir_a_display}' has the name '{name}'
                        B) An artist in directory '{dir_b_display}' has a matching alias '{name}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    errors.push(error);
                } else if let Some(alias) = artist_a.aliases_ref()
                    .into_iter()
                    .find(|alias_a|
                        artist_b.aliases_ref()
                            .into_iter()
                            .any(|alias_b| alias_b == *alias_a)
                    )
                {
                    let dir_a = &artist_a.source_path.filesystem_relative();
                    let dir_b = &artist_b.source_path.filesystem_relative();

                    let error = formatdoc!("
                        Two artists with the same alias exist (which is not supported):

                        A) An artist in directory '{dir_a}' has the alias '{alias}'
                        B) An artist in directory '{dir_b}' also has the alias '{alias}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    errors.push(error);
                }
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    pub fn faircamp_signature(&self) -> bool {
        self.manifest.locals.faircamp_signature.is_set()
    }

    pub fn favicon(&self) -> &Favicon {
        self.manifest.locals.favicon
            .value()
            .unwrap_or(&Favicon::Default)
    }

    pub fn get_any(&self, source_path: &SourcePath) -> Option<GetAny> {
        self.dirs
            .iter()
            .find_map(|site_subdir| site_subdir.get_any(source_path))
    }

    // TODO: Where do/should we cover errors like permalink conflicts and such?
    //
    /// Collects and returns all errors throughout the entire site tree
    pub fn global_errors(&self) -> Vec<Error> {
        let mut errors = Vec::new();

        let root_source_path = SourcePath::root_path();

        for dir_error in &self.dir_errors {
            let error = Error::with_source_path(
                root_source_path.clone(),
                dir_error.clone()
            );

            errors.push(error);
        }
        
        self.manifest.collect_errors(&mut errors, &root_source_path.join_file("site.eno"));

        fn recursively_append(
            mut errors: &mut Vec<Error>,
            site_subdir: &SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(artist) => {
                    artist.collect_errors(&mut errors);
                }
                SiteSubdir::Catalog(catalog) => {
                    catalog.collect_errors(&mut errors);
                }
                SiteSubdir::Group(site_group) => {
                    site_group.collect_errors(&mut errors);

                    for site_subdir in &site_group.dirs {
                        recursively_append(errors, site_subdir);
                    }
                }
                SiteSubdir::Invalid(invalid_dir) => {
                    let error = Error::with_source_path(
                        invalid_dir.source_path.clone(),
                        &invalid_dir.error
                    );

                    errors.push(error);
                }
                SiteSubdir::Multitrack(multitrack) => {
                    multitrack.collect_errors(&mut errors);

                    fn recursively_append(
                        mut errors: &mut Vec<Error>,
                        multitrack_subdir: &MultitrackSubdir
                    ) {
                        match multitrack_subdir {
                            MultitrackSubdir::Group(track_group) => {
                                track_group.collect_errors(&mut errors);

                                for multitrack_subdir in &track_group.dirs {
                                    recursively_append(errors, multitrack_subdir);
                                }
                            }
                            MultitrackSubdir::Invalid(invalid_dir) => {
                                let error = Error::with_source_path(
                                    invalid_dir.source_path.clone(),
                                    &invalid_dir.error
                                );

                                errors.push(error);
                            }
                            MultitrackSubdir::Track(track) => {
                                track.collect_errors(&mut errors);
                            }
                        }
                    }

                    for multitrack_subdir in &multitrack.dirs {
                        recursively_append(errors, multitrack_subdir)
                    }
                }
                SiteSubdir::Track(track) => {
                    track.collect_errors(&mut errors);
                }
            }
        }

        for site_subdir in &self.dirs {
            recursively_append(&mut errors, site_subdir)
        }

        errors
    }

    pub fn local_error_count(&self) -> usize {
        let mut count = 0;
        count += self.dir_errors.len();        
        self.manifest.count_errors(&mut count);
        count
    }

    pub fn manifest_path(&self, context: &Context) -> PathBuf {
        context.site_dir.join("site.eno")
    }

    pub fn metadata(&self) -> Option<&SiteMetadata> {
        self.manifest.locals.metadata.value()
    }

    pub fn new() -> Site {
        let manifest = Manifest::new(
            SiteDefaults::new(),
            SiteOptions::new()
        );

        Site {
            dir_errors: Vec::new(),
            dirs: Vec::new(),
            feature_support_artists: false,
            label_mode: false,
            locale: Locale::default(),
            main_artists: Vec::new(),
            manifest,
            show_support_artists: false,
            unrecoverable_errors: Vec::new(),
            // Changing this can invalidate urls of already deployed faircamp
            // sites, handle with care.
            url_salt: String::from("")
        }
    }

    /// Returns all non-unlisted multitracks/tracks on the catalog as
    /// atomically counted references (freely movable and cloneable across
    /// threads).
    pub fn public_releases_arc(&self) -> Vec<ReleaseArc> {
        fn recursively_append(
            releases: &mut Vec<ReleaseArc>,
            site_subdir: &SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) => (),
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(releases, site_subdir);
                    }
                }
                SiteSubdir::Multitrack(multitrack) => {
                    if !multitrack.unlisted() {
                        let release = ReleaseArc::Multitrack(Arc::clone(multitrack));
                        releases.push(release);
                    }
                }
                SiteSubdir::Track(track) => {
                    if !track.unlisted() {
                        let release = ReleaseArc::Track(Arc::clone(track));
                        releases.push(release);
                    }
                }
            }
        }

        let mut releases = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut releases, site_subdir)
        }

        releases
    }

    /// Returns all non-unlisted multitracks/tracks on the catalog as
    /// references (constrained to the current thread and catalog lifetime).
    pub fn public_releases_ref<'a>(&'a self) -> Vec<ReleaseRef<'a>> {
        fn recursively_append<'a>(
            releases: &mut Vec<ReleaseRef<'a>>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Catalog(_) => (),
                SiteSubdir::Invalid(_) => (),
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(releases, site_subdir);
                    }
                }
                SiteSubdir::Multitrack(multitrack) => {
                    if !multitrack.unlisted() {
                        let release = ReleaseRef::Multitrack(&multitrack);
                        releases.push(release);
                    }
                }
                SiteSubdir::Track(track) => {
                    if !track.unlisted() {
                        let release = ReleaseRef::Track(&track);
                        releases.push(release);
                    }
                }
            }
        }

        let mut releases = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut releases, site_subdir)
        }

        releases
    }

    /// Returns all non-offline artists on the catalog as references
    /// (constrained to the current thread and catalog lifetime).
    pub fn published_artists_ref<'a>(&'a self) -> Vec<&'a Artist> {
        fn recursively_append<'a>(
            artists: &mut Vec<&'a Artist>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(artist) => {
                    if !artist.offline() {
                        artists.push(artist);
                    }
                }
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(artists, site_subdir);
                    }
                }
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) |
                SiteSubdir::Multitrack(_) |
                SiteSubdir::Track(_) => ()
            }
        }

        let mut artists = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut artists, site_subdir)
        }

        artists
    }

    pub fn read<R: Reporter>(
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>
    ) -> Result<Site, io::Error> {
        let mut site = Site::new();

        site.read_site_dir(
            cache,
            context,
            processing
        )?;

        if let Err(errors) = site.detect_artist_name_collisions() {
            for error in errors {
                site.unrecoverable_errors.push(error);
            }
        }

        if let Err(errors) = site.validate_permalinks() {
            for error in errors {
                site.unrecoverable_errors.push(error);
            }
        }

        // TODO: Figure out resolution in place (this mixes together things in the manifest
        // with intermediate processing ... probably needs to be untangled somehow)
        //
        // if let Some(site_metadata) = &mut site.metadata() {
        //     if let Err(missing_filenames) = site_metadata.resolve_filename_references(site.assets()) {
        //         for filename in &missing_filenames {
        //             let error = format!("The filename reference '{{{}}}' inside site_metadata could not be resolved.", filename);
        //             site.unrecoverable_errors.push(error);
        //         }
        //     }
        // }

        Ok(site)
    }

    fn read_site_dir<R: Reporter>(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>
    ) -> Result<(), io::Error> {
        info!("Reading catalog directory {}", context.site_dir.display());

        let fair_dir = FairDir::read(
            context,
            &context.site_dir.clone(),
            processing
        )?;

        if fair_dir.artist_manifest.is_some() {
            let site_dir_display = context.site_dir.display();
            let message = format!("An artist.eno manifest may not be placed at the root of the site directory, however it was found there (at '{site_dir_display}'). Please move it into its own (artist) directory");
            self.dir_errors.push(message);
        }

        if fair_dir.catalog_manifest.is_some() {
            let site_dir_display = context.site_dir.display();
            let message = format!("A catalog.eno manifest may not be placed at the root of the site directory, however it was found there (at '{site_dir_display}'). Please move it into its own (catalog) directory");
            self.dir_errors.push(message);
        }

        if fair_dir.defaults_manifest.is_some() {
            let site_dir_display = context.site_dir.display();
            let message = format!("A defaults.eno manifest may not be placed at the root of the site directory, however it was found there (at '{site_dir_display}'). Site-wide defaults can be specified in the site.eno manifest. Otherwise, please move it into its own directory");
            self.dir_errors.push(message);
        }

        if fair_dir.multitrack_manifest.is_some() {
            let site_dir_display = context.site_dir.display();
            let message = format!("A multitrack.eno manifest may not be placed at the root of the site directory, however it was found there (at '{site_dir_display}'). Please move it into its own (multitrack) directory");
            self.dir_errors.push(message);
        }

        if fair_dir.track_manifest.is_some() {
            let site_dir_display = context.site_dir.display();
            let message = format!("A track.eno manifest may not be placed at the root of the site directory, however it was found there (at '{site_dir_display}'). Please move it into its own (track) directory");
            self.dir_errors.push(message);
        }

        if let Some(site_manifest) = &fair_dir.site_manifest {
            info!("Reading site manifest {}", site_manifest.display());

            let manifest_content = fs::read_to_string(site_manifest)?;

            self.apply_manifest(
                cache,
                manifest_content,
                context
            );
        }

        self.dirs = fair_dir.dirs
            .par_iter()
            .map(|dir_path| {
                SiteSubdir::read(
                    cache,
                    context,
                    dir_path,
                    processing,
                    self.manifest.defaults.propagate(&Origin::Site)
                )
            })
            .collect::<Result<Vec<SiteSubdir>, io::Error>>()?;

        Ok(())
    }

    /// Regenerates the in-memory content (= stored eno markup) of the
    /// manifest, but notably does not write the manifest file to disk.
    pub fn regenerate_manifest_in_memory(
        &mut self,
        context: &Context
    ) -> Result<(), UpdateError> {
        if self.manifest.syntax_error.is_some() {
            return Err(UpdateError::InvalidManifest);
        }

        let mut emitter = Emitter::new();

        self.manifest.defaults.artist.emit(&mut emitter);
        self.manifest.defaults.catalog.emit(&mut emitter);
        self.manifest.defaults.multitrack.emit(&mut emitter);
        self.manifest.defaults.track.emit(&mut emitter);
        self.manifest.locals.emit(&mut emitter);
        self.manifest.emit_comments(&mut emitter);
        self.manifest.emit_invalid_options(&mut emitter);

        self.manifest.content = emitter.emit();

        Ok(())
    }

    /// Returns all multitracks/tracks on the catalog as atomically counted
    /// references (freely movable and cloneable across threads). Use
    /// [public_releases_arc] to get only multitracks/tracks that are not
    /// unlisted.
    pub fn releases_arc(&self) -> Vec<ReleaseArc> {
        fn recursively_append(
            releases: &mut Vec<ReleaseArc>,
            site_subdir: &SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) => (),
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(releases, site_subdir);
                    }
                }
                SiteSubdir::Multitrack(multitrack) => {
                    let release = ReleaseArc::Multitrack(Arc::clone(multitrack));
                    releases.push(release);
                }
                SiteSubdir::Track(track) => {
                    let release = ReleaseArc::Track(Arc::clone(track));
                    releases.push(release);
                }
            }
        }

        let mut releases = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut releases, site_subdir)
        }

        releases
    }

    /// Returns all non-unlisted multitracks/tracks on the catalog as
    /// references (constrained to the current thread and catalog lifetime).
    /// Use [public_releases_arc] to get only multitracks/tracks that are not
    /// unlisted.
    pub fn releases_ref<'a>(&'a self) -> Vec<ReleaseRef<'a>> {
        fn recursively_append<'a>(
            releases: &mut Vec<ReleaseRef<'a>>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) => (),
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(releases, site_subdir);
                    }
                }
                SiteSubdir::Multitrack(multitrack) => {
                    let release = ReleaseRef::Multitrack(&multitrack);
                    releases.push(release);
                }
                SiteSubdir::Track(track) => {
                    let release = ReleaseRef::Track(&track);
                    releases.push(release);
                }
            }
        }

        let mut releases = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut releases, site_subdir)
        }

        releases
    }

    pub fn title(&self, context: &Context) -> String {
        // Preferably utilize an explicitly user-set title
        if let Some(catalog_title) = &self.manifest.locals.title.value() {
            return catalog_title.to_string()
        }

        // If an artist is associated with the index page, use its name as a
        // fallback title
        for artist in self.artists_ref() {
            if artist.index_page() {
                return artist.name().to_string();
            }
        }

        // If a release or track is associated with the index page, use its
        // name as a fallback title
        for release in self.releases_ref() {
            match release {
                ReleaseRef::Multitrack(multitrack) => {
                    if multitrack.index_page() {
                        return multitrack.title();
                    }
                }
                ReleaseRef::Track(track) => {
                    if track.index_page() {
                        return track.title();
                    }
                }
            }
        }

        // If nothing else is available, use the catalog directory name as
        // title, or if even that is missing somewhow, fall back
        // to "Faircamp"
        match context.site_dir.file_name() {
            Some(site_dir_name) => site_dir_name.to_string_lossy().to_string(),
            None => String::from("Faircamp")
        }
    }

    /// Resets and reloads the manifest from the passed content string in
    /// memory only - this notably does not write the manifest file to disk.
    pub fn update_manifest_in_memory(
        &mut self,
        cache: &Mutex<Cache>,
        content: String,
        context: &Context,
    ) {
        self.manifest = Manifest::new(SiteDefaults::new(), SiteOptions::new());

        self.apply_manifest(
            cache,
            content,
            context
        );
    }

    /// Checks the (either auto-generated or user-assigned) permalinks of all
    /// artists and releases in the catalog, printing errors when any two
    /// conflict with each other. Also prints warnings if there are
    /// auto-generated permalinks, as these are not truly permanent and
    /// should be replaced with manually specified ones. Returns whether all
    /// permalinks were valid (i.e.: whether no conflicts were found).
    fn validate_permalinks(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        let mut generated_permalinks = (None, None, None, 0);
        let mut used_permalinks: HashMap<String, PermalinkUsage> = HashMap::new();

        let mut add_generated_usage = |usage: &PermalinkUsage| {
            if generated_permalinks.2.is_some() {
                generated_permalinks.3 += 1;
            } else {
                let label = match usage {
                    PermalinkUsage::Artist { artist, .. } => format!("artist '{}'", artist.name()),
                    PermalinkUsage::Multitrack { multitrack, .. } => format!("multitrack '{}'", multitrack.title()),
                    PermalinkUsage::Track { track, .. } => format!("track '{}'", track.title())
                };

                if generated_permalinks.1.is_some() {
                    generated_permalinks.2 = Some(label);
                } else if generated_permalinks.0.is_some() {
                    generated_permalinks.1 = Some(label);
                } else {
                    generated_permalinks.0 = Some(label);
                }
            }
        };

        for release in &self.releases_arc() {
            match release {
                ReleaseArc::Multitrack(multitrack) => {
                    let permalink = multitrack.permalink();

                    if let Some(previous_usage) = used_permalinks.get(&permalink.value) {
                        let generated_or_assigned = permalink.generated_or_assigned_str();
                        let title = multitrack.title();
                        let previous_usage_formatted = previous_usage.as_string();
                        let multitrack_dir = multitrack.source_path.filesystem_relative();
                        let value = &permalink.value;

                        let error = formatdoc!("
                            Two permalinks are in conflict (= two different pages are competing for the same URL):

                            A) The multitrack release '{title}' from directory '{multitrack_dir}' has the {generated_or_assigned} permalink '{value}'
                            B) {previous_usage_formatted}

                            {PERMALINK_CONFLICT_RESOLUTION_HINT}
                        ");

                        errors.push(error);
                    } else {
                        let usage = PermalinkUsage::Multitrack {
                            multitrack: Arc::clone(multitrack),
                            permalink: permalink.clone()
                        };

                        if permalink.generated {
                            add_generated_usage(&usage);
                        }

                        used_permalinks.insert(permalink.value, usage);
                    }

                    for track in multitrack.tracks_arc() {
                        let permalink = track.permalink(Some(multitrack));

                        if let Some(previous_usage) = used_permalinks.get(&permalink.value) {
                            let generated_or_assigned = permalink.generated_or_assigned_str();
                            let title = track.title();
                            let previous_usage_formatted = previous_usage.as_string();
                            let track_path = track.source_path.filesystem_relative();
                            let value = &permalink.value;

                            let error = formatdoc!("
                                Two permalinks are in conflict (= two different pages are competing for the same URL):

                                A) The track '{title}' from path '{track_path}' has the {generated_or_assigned} permalink '{value}'
                                B) {previous_usage_formatted}

                                {PERMALINK_CONFLICT_RESOLUTION_HINT}
                            ");

                            errors.push(error);
                        } else {
                            let usage = PermalinkUsage::Track {
                                permalink: permalink.clone(),
                                track: Arc::clone(&track)
                            };

                            if permalink.generated {
                                add_generated_usage(&usage);
                            }

                            used_permalinks.insert(permalink.value, usage);
                        }
                    }
                }
                ReleaseArc::Track(track) => {
                    let permalink = track.permalink(None);

                    if let Some(previous_usage) = used_permalinks.get(&permalink.value) {
                        let generated_or_assigned = permalink.generated_or_assigned_str();
                        let title = track.title();
                        let previous_usage_formatted = previous_usage.as_string();
                        let track_path = track.source_path.filesystem_relative();
                        let value = &permalink.value;

                        let error = formatdoc!("
                            Two permalinks are in conflict (= two different pages are competing for the same URL):

                            A) The track '{title}' from path '{track_path}' has the {generated_or_assigned} permalink '{value}'
                            B) {previous_usage_formatted}

                            {PERMALINK_CONFLICT_RESOLUTION_HINT}
                        ");

                        errors.push(error);
                    } else {
                        let usage = PermalinkUsage::Track {
                            permalink: permalink.clone(),
                            track: Arc::clone(track)
                        };

                        if permalink.generated {
                            add_generated_usage(&usage);
                        }

                        used_permalinks.insert(permalink.value, usage);
                    }
                }
            }
        }

        for artist in &self.artists_arc() {
            let permalink = artist.permalink();

            if let Some(previous_usage) = used_permalinks.get(&permalink.value) {
                let generated_or_assigned = permalink.generated_or_assigned_str();
                let name = artist.name();
                let previous_usage_formatted = previous_usage.as_string();
                let value = &permalink.value;

                let resolution_hint = match &previous_usage {
                    PermalinkUsage::Artist { .. } => {
                        // TODO: This resolution hint is actually
                        // outdated/wrong - update as soon as the new
                        // architecture consolidates to its final state.
                        indoc!(r#"
                            When two artist permalinks are in conflict, a likely cause is that it is actually one and the same artist,
                            whose name has just been spelled differently on different releases or tracks (e.g. "Alice" being spelled as
                            "alice" or "Älicë" too). In such cases there are three possible solutions:

                            1. Unify/correct the tags to use the same spelling on all audio files (e.g. using a tag editor)

                            2. Expliclity define the artist in an artist.eno manifest, defining aliases for them:

                               name: Alice
                               aliases:
                               - alice
                               - Älicë

                            3. Explicitly define the artist in a catalog.eno manifest using a shortcut artist definition with aliases:

                               artist:
                               name = Alice
                               alias = alice
                               alias = Älicë

                            If in your case there are actually two separate artists whose permalinks just happen to conflict,
                            use the 'permalink: example' option to manually specify a permalink on at least one of them to
                            resolve the conflict.
                        "#)
                    }
                    PermalinkUsage::Multitrack { .. } => PERMALINK_CONFLICT_RESOLUTION_HINT,
                    PermalinkUsage::Track { .. } => PERMALINK_CONFLICT_RESOLUTION_HINT
                };

                // TODO: Augment with source_path information
                let error = formatdoc!("
                    Two permalinks are in conflict (= two different pages are competing for the same URL):

                    A) The artist '{name}' has the {generated_or_assigned} permalink '{value}'
                    B) {previous_usage_formatted}

                    {resolution_hint}
                ");

                errors.push(error);
            } else {
                let usage = PermalinkUsage::Artist {
                    artist: Arc::clone(artist),
                    permalink: permalink.clone()
                };

                if permalink.generated {
                    add_generated_usage(&usage);
                }

                used_permalinks.insert(permalink.value, usage);
            }
        }

        match generated_permalinks {
            (None, None, None, 0) => (),
            (Some(first), None, None, 0) => {
                // TODO: Here and below attach to some "recommendations" Vec on Site?
                // (Either way needs to be moved somewhere, GUI does not see it right now)
                eprintln!("The {} has no user-assigned permalink, it is recommended to assign one.", first);
            }
            (Some(first), Some(second), None, 0) => {
                eprintln!("The {} and the {} have no user-assigned permalinks, it is recommended to assign some.", first, second);
            }
            (Some(first), Some(second), Some(third), 0) => {
                eprintln!("The {}, the {} and the {} have no user-assigned permalinks, it is recommended to assign some.", first, second, third);
            }
            (Some(first), Some(second), Some(third), further) => {
                eprintln!("The {}, the {}, the {} and {} other things have no user-assigned permalinks, it is recommended to assign some.", first, second, third, further);
            }
            _ => unreachable!()
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Writes the manifest to disk using the latest loaded (or re-generated)
    /// content of the manifest
    pub fn write_manifest_to_disk(
        &self,
        context: &Context
    ) -> Result<(), UpdateError> {
        // TODO: Redundant check as we do not even permit regeneration of the
        // manifest in this case (which precedes this step), but maybe we can
        // change our modeling/abstraction to avoid this question altogether?
        if self.manifest.syntax_error.is_some() {
            return Err(UpdateError::InvalidManifest);
        }

        let manifest_path = self.manifest_path(context);

        self.manifest.write_to_disk(&manifest_path)?;

        Ok(())
    }
}
