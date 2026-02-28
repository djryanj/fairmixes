// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::fs;
use std::io;
use std::sync::{Arc, Mutex};

use indoc::{formatdoc, indoc};
use log::info;
use rayon::prelude::*;

use crate::{
    Artist,
    Cache,
    CacheOptimization,
    CatalogGroup,
    CatalogSubdir,
    Context,
    DescribedImage,
    DownloadAccess,
    DownloadFormat,
    ExtraDownloads,
    FairDir,
    Favicon,
    Feeds,
    ImageView,
    Link,
    Locale,
    NonPropagatingOut,
    PermalinkUsage,
    PodcastPropagatingOut,
    Price,
    Processing,
    Propagation,
    PropagatingOut,
    Release,
    ReleaseGroup,
    ReleaseSubdir,
    Reporter,
    SiteAsset,
    SiteMetadata,
    SitePropagatingProps,
    SiteUrl,
    SourceDir,
    StreamingQuality,
    TagAgenda,
    ThemePropagatingOut,
    Track,
    TrackNumbering
};
use crate::manifest::read_catalog_manifest;

const PERMALINK_CONFLICT_RESOLUTION_HINT: &str = "In order to resolve the conflict, explicitly specify non-conflicting permalinks for all involved artists/releases through manifests using the 'permalink: example' option.";

#[derive(Clone, Debug)]
pub struct Catalog {
    /// Regardless of how the user supplied it, we are storing the base_url in
    /// a normalized form that ensures a trailing slash is always present
    /// (https://example.com/).
    pub base_url: Option<SiteUrl>,
    pub cache_optimization: CacheOptimization,
    pub clean_urls: bool,
    pub copy_link: PropagatingOut<bool>,
    pub defaults_manifest_errors: Vec<String>,
    pub dir_errors: Vec<String>,
    pub dirs: Vec<CatalogSubdir>,
    pub download_codes: PropagatingOut<Vec<String>>,
    pub embedding: PropagatingOut<bool>,
    pub faircamp_signature: bool,
    pub favicon: Favicon,
    /// Whether support artists should get their own
    /// pages and be linked to them
    pub feature_support_artists: bool,
    pub home_image: Option<DescribedImage>,
    pub label_mode: bool,
    pub locale: Locale,
    pub links: Vec<Link>,
    /// Whether an m3u playlist should be generated and provided for the
    /// catalog
    pub feeds: PropagatingOut<Feeds>,
    pub m3u: PropagatingOut<bool>,
    pub main_artists: Vec<Arc<Artist>>,
    pub manifest_errors: Vec<String>,
    pub more: Option<String>,
    /// Optional custom label for the button that (by default) says "More" on the
    /// catalog homepage and points to additional long-form content for the catalog.
    pub more_label: NonPropagatingOut<Option<String>>,
    /// Whether to include Open Graph metadata tags on all major pages (pages not intended
    /// for sharing generally don't render Open graph tags)
    pub opengraph: PropagatingOut<bool>,
    pub payment_info: PropagatingOut<Option<String>>,
    pub podcast: PodcastPropagatingOut,
    pub propagating_props: SitePropagatingProps,
    pub release_download_access: PropagatingOut<DownloadAccess>,
    pub release_download_formats: PropagatingOut<Vec<DownloadFormat>>,
    pub release_extra_downloads: PropagatingOut<ExtraDownloads>,
    pub release_price: PropagatingOut<Price>,
    pub show_support_artists: bool,
    /// Files specified through the site_assets option that are meant to be
    /// included in the build, e.g. to reference/include them from custom
    /// site_metadata.
    pub site_assets: Vec<SiteAsset>,
    /// Arbitrary html content with interpolated filenames like {{example.css}}
    /// specified through the site_metadata option that is injected into the
    /// <head>…</head> section on all rendered pages.
    pub site_metadata: Option<SiteMetadata>,
    pub speed_controls: PropagatingOut<bool>,
    pub streaming_quality: PropagatingOut<StreamingQuality>,
    pub synopsis: Option<String>,
    pub tag_agenda: PropagatingOut<TagAgenda>,
    pub theme: ThemePropagatingOut,
    pub title: Option<String>,
    pub track_download_access: PropagatingOut<DownloadAccess>,
    pub track_download_formats: PropagatingOut<Vec<DownloadFormat>>,
    pub track_extra_downloads: PropagatingOut<bool>,
    pub track_price: PropagatingOut<Price>,
    pub track_numbering: PropagatingOut<TrackNumbering>,
    pub unlock_info: PropagatingOut<Option<String>>,
    pub unrecoverable_errors: Vec<String>,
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

pub enum FlatReleaseArc {
    Multitrack(Arc<Release>),
    Track(Arc<Track>)
}

pub enum FlatReleaseRef<'a> {
    Multitrack(&'a Release),
    Track(&'a Track)
}

pub enum GetAny {
    Artist(Arc<Artist>),
    Catalog(Arc<Catalog>),
    CatalogGroup(Arc<CatalogGroup>),
    Multitrack(Arc<Release>),
    MultitrackGroup(Arc<ReleaseGroup>),
    Track(Arc<Track>)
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

/// Gets passed the images found in a release directory. Checks against a few
/// hardcoded filenames (the usual suspects) to determine which image is most
/// likely to be the intended release cover image.
pub fn pick_best_cover_image(image_views: &[ImageView]) -> Option<DescribedImage> {
    struct Candidate<'a> {
        image_view: &'a ImageView,
        rank: usize
    }

    let mut candidate_option: Option<Candidate> = None;

    for image_view in image_views {
        let file_stem = image_view.file_meta.path
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .to_lowercase();

        let rank = match file_stem.as_str() {
            "cover" => 1,
            "front" => 2,
            "album" => 3,
            _ => 4
        };

        if candidate_option.as_ref().is_none_or(|candidate| rank < candidate.rank) {
            candidate_option = Some(Candidate {
                image_view,
                rank
            });
        }
    }

    candidate_option.map(|candidate| {
        DescribedImage::new(None, candidate.image_view.clone())
    })
}

impl Catalog {
    /// Returns all artists on the catalog as references (constrained to the
    /// current thread and catalog lifetime).
    pub fn artists_arc(&self) -> Vec<Arc<Artist>> {
        fn recursively_append(
            catalog_subdir: &CatalogSubdir,
            artists: &mut Vec<Arc<Artist>>
        ) {
            match catalog_subdir {
                CatalogSubdir::Artist(artist) => {
                    artists.push(Arc::clone(artist));
                }
                CatalogSubdir::Group(catalog_group) => {
                    for dir in &catalog_group.dirs {
                        recursively_append(dir, artists);
                    }
                }
                CatalogSubdir::Invalid(_) |
                CatalogSubdir::Release(_) |
                CatalogSubdir::Track(_) => ()
            }
        }

        let mut artists = Vec::new();

        for dir in &self.dirs {
            recursively_append(dir, &mut artists)
        }

        artists
    }

    /// Returns all artists on the catalog as references (constrained to the
    /// current thread and catalog lifetime).
    pub fn artists_ref<'a>(&'a self) -> Vec<&'a Artist> {
        fn recursively_append<'a>(
            catalog_subdir: &'a CatalogSubdir,
            artists: &mut Vec<&'a Artist>
        ) {
            match catalog_subdir {
                CatalogSubdir::Artist(artist) => {
                    artists.push(artist);
                }
                CatalogSubdir::Group(catalog_group) => {
                    for dir in &catalog_group.dirs {
                        recursively_append(dir, artists);
                    }
                }
                CatalogSubdir::Invalid(_) |
                CatalogSubdir::Release(_) |
                CatalogSubdir::Track(_) => ()
            }
        }

        let mut artists = Vec::new();

        for dir in &self.dirs {
            recursively_append(dir, &mut artists)
        }

        artists
    }

    pub fn errors(&self) -> Vec<String> {
        let mut errors = Vec::new();

        errors.append(&mut self.dir_errors.clone());
        errors.append(&mut self.manifest_errors.clone());

        fn recursively_append(
            catalog_subdir: &CatalogSubdir,
            errors: &mut Vec<String>
        ) {
            match catalog_subdir {
                CatalogSubdir::Artist(artist) => {
                    errors.append(&mut artist.dir_errors.clone());
                    errors.append(&mut artist.manifest_errors.clone());
                }
                CatalogSubdir::Group(catalog_group) => {
                    for dir in &catalog_group.dirs {
                        recursively_append(dir, errors);
                    }
                }
                CatalogSubdir::Invalid(invalid_dir) => {
                    errors.push(invalid_dir.error.clone());
                }
                CatalogSubdir::Release(release) => {
                    errors.append(&mut release.dir_errors.clone());
                    errors.append(&mut release.manifest_errors.clone());

                    fn recursively_append(
                        release_subdir: &ReleaseSubdir,
                        errors: &mut Vec<String>
                    ) {
                        match release_subdir {
                            ReleaseSubdir::Group(release_group) => {
                                for dir in &release_group.dirs {
                                    recursively_append(dir, errors);
                                }
                            }
                            ReleaseSubdir::Invalid(invalid_dir) => {
                                errors.push(invalid_dir.error.clone());
                            }
                            ReleaseSubdir::Track(track) => {
                                errors.append(&mut track.dir_errors.clone());
                                errors.append(&mut track.manifest_errors.clone());
                            }
                        }
                    }

                    let mut tracks = Vec::new();

                    for dir in &release.dirs {
                        recursively_append(dir, &mut tracks)
                    }
                }
                CatalogSubdir::Track(track) => {
                    errors.append(&mut track.dir_errors.clone());
                    errors.append(&mut track.manifest_errors.clone());
                }
            }
        }

        for dir in &self.dirs {
            recursively_append(dir, &mut errors)
        }

        errors
    }

    pub fn get_any(&self, source_dir: &SourceDir) -> Option<GetAny> {
        self.dirs
            .iter()
            .find_map(|catalog_subdir| catalog_subdir.get_any(source_dir))
    }

    pub fn new() -> Catalog {
        Catalog {
            base_url: None,
            cache_optimization: CacheOptimization::Default,
            clean_urls: true,
            copy_link: PropagatingOut::new(true),
            defaults_manifest_errors: Vec::new(),
            dir_errors: Vec::new(),
            dirs: Vec::new(),
            download_codes: PropagatingOut::new(Vec::new()),
            embedding: PropagatingOut::new(false),
            faircamp_signature: true,
            favicon: Favicon::Default,
            feature_support_artists: false,
            feeds: PropagatingOut::new(Feeds::DEFAULT),
            home_image: None,
            label_mode: false,
            links: Vec::new(),
            locale: Locale::default(),
            m3u: PropagatingOut::new(false),
            main_artists: Vec::new(),
            manifest_errors: Vec::new(),
            more: None,
            more_label: NonPropagatingOut::new(None),
            opengraph: PropagatingOut::new(false),
            payment_info: PropagatingOut::new(None),
            podcast: PodcastPropagatingOut::new(),
            propagating_props: SitePropagatingProps::empty(),
            release_download_access: PropagatingOut::new(DownloadAccess::Free),
            release_download_formats: PropagatingOut::new(Vec::new()),
            release_extra_downloads: PropagatingOut::new(ExtraDownloads::BUNDLED),
            release_price: PropagatingOut::new(Price::default()),
            show_support_artists: false,
            site_assets: Vec::new(),
            site_metadata: None,
            speed_controls: PropagatingOut::new(false),
            streaming_quality: PropagatingOut::new(StreamingQuality::Standard),
            synopsis: None,
            tag_agenda: PropagatingOut::new(TagAgenda::normalize()),
            theme: ThemePropagatingOut::new(),
            title: None,
            track_download_access: PropagatingOut::new(DownloadAccess::Free),
            track_download_formats: PropagatingOut::new(Vec::new()),
            track_extra_downloads: PropagatingOut::new(true),
            track_numbering: PropagatingOut::new(TrackNumbering::ArabicDotted),
            track_price: PropagatingOut::new(Price::default()),
            unlock_info: PropagatingOut::new(None),
            unrecoverable_errors: Vec::new(),
            // Changing this can invalidate urls of already deployed faircamp
            // sites, handle with care.
            url_salt: String::from("")
        }
    }

    pub fn propagate(&self) -> Propagation {
        Propagation {
            copy_link: self.copy_link.propagate(),
            download_codes: self.download_codes.propagate(),
            embedding: self.embedding.propagate(),
            feeds: self.feeds.propagate(),
            m3u: self.m3u.propagate(),
            more_label: self.more_label.propagate(),
            opengraph: self.opengraph.propagate(),
            payment_info: self.payment_info.propagate(),
            podcast: self.podcast.propagate(),
            release_download_access: self.release_download_access.propagate(),
            release_download_formats: self.release_download_formats.propagate(),
            release_extra_downloads: self.release_extra_downloads.propagate(),
            release_price: self.release_price.propagate(),
            speed_controls: self.speed_controls.propagate(),
            streaming_quality: self.streaming_quality.propagate(),
            tag_agenda: self.tag_agenda.propagate(),
            theme: self.theme.propagate(),
            track_download_access: self.track_download_access.propagate(),
            track_download_formats: self.track_download_formats.propagate(),
            track_extra_downloads: self.track_extra_downloads.propagate(),
            track_price: self.track_price.propagate(),
            track_numbering: self.track_numbering.propagate(),
            unlock_info: self.unlock_info.propagate()
        }
    }

    /// Returns all non-unlisted multitracks/tracks on the catalog as
    /// atomically counted references (freely movable and cloneable across
    /// threads).
    pub fn public_releases_arc(&self) -> Vec<FlatReleaseArc> {
        fn recursively_append(
            catalog_subdir: &CatalogSubdir,
            flat_releases: &mut Vec<FlatReleaseArc>
        ) {
            match catalog_subdir {
                CatalogSubdir::Artist(_) |
                CatalogSubdir::Invalid(_) => (),
                CatalogSubdir::Group(catalog_group) => {
                    for dir in &catalog_group.dirs {
                        recursively_append(dir, flat_releases);
                    }
                }
                CatalogSubdir::Release(release) => {
                    if !release.unlisted {
                        let flat_release = FlatReleaseArc::Multitrack(Arc::clone(release));
                        flat_releases.push(flat_release);
                    }
                }
                CatalogSubdir::Track(track) => {
                    if !track.unlisted {
                        let flat_release = FlatReleaseArc::Track(Arc::clone(track));
                        flat_releases.push(flat_release);
                    }
                }
            }
        }

        let mut flat_releases = Vec::new();

        for dir in &self.dirs {
            recursively_append(dir, &mut flat_releases)
        }

        flat_releases
    }

    /// Returns all non-unlisted multitracks/tracks on the catalog as
    /// references (constrained to the current thread and catalog lifetime).
    pub fn public_releases_ref<'a>(&'a self) -> Vec<FlatReleaseRef<'a>> {
        fn recursively_append<'a>(
            catalog_subdir: &'a CatalogSubdir,
            flat_releases: &mut Vec<FlatReleaseRef<'a>>
        ) {
            match catalog_subdir {
                CatalogSubdir::Artist(_) |
                CatalogSubdir::Invalid(_) => (),
                CatalogSubdir::Group(catalog_group) => {
                    for dir in &catalog_group.dirs {
                        recursively_append(dir, flat_releases);
                    }
                }
                CatalogSubdir::Release(release) => {
                    if !release.unlisted {
                        let flat_release = FlatReleaseRef::Multitrack(&release);
                        flat_releases.push(flat_release);
                    }
                }
                CatalogSubdir::Track(track) => {
                    if !track.unlisted {
                        let flat_release = FlatReleaseRef::Track(&track);
                        flat_releases.push(flat_release);
                    }
                }
            }
        }

        let mut flat_releases = Vec::new();

        for dir in &self.dirs {
            recursively_append(dir, &mut flat_releases)
        }

        flat_releases
    }

    /// Returns all non-offline artists on the catalog as references
    /// (constrained to the current thread and catalog lifetime).
    pub fn published_artists_ref<'a>(&'a self) -> Vec<&'a Artist> {
        fn recursively_append<'a>(
            catalog_subdir: &'a CatalogSubdir,
            artists: &mut Vec<&'a Artist>
        ) {
            match catalog_subdir {
                CatalogSubdir::Artist(artist) => {
                    if !artist.offline {
                        artists.push(artist);
                    }
                }
                CatalogSubdir::Group(catalog_group) => {
                    for dir in &catalog_group.dirs {
                        recursively_append(dir, artists);
                    }
                }
                CatalogSubdir::Invalid(_) |
                CatalogSubdir::Release(_) |
                CatalogSubdir::Track(_) => ()
            }
        }

        let mut artists = Vec::new();

        for dir in &self.dirs {
            recursively_append(dir, &mut artists)
        }

        artists
    }

    pub fn read<R: Reporter>(
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>
    ) -> Result<Catalog, io::Error> {
        let mut catalog = Catalog::new();

        catalog.read_catalog_dir(
            cache,
            context,
            processing
        )?;

        if let Err(errors) = catalog.detect_artist_name_collisions() {
            for error in errors {
                catalog.unrecoverable_errors.push(error);
            }
        }

        if let Err(errors) = catalog.validate_permalinks() {
            for error in errors {
                catalog.unrecoverable_errors.push(error);
            }
        }

        if let Some(site_metadata) = &mut catalog.site_metadata {
            if let Err(missing_filenames) = site_metadata.resolve_filename_references(&catalog.site_assets) {
                for filename in &missing_filenames {
                    let error = format!("The filename reference '{{{}}}' inside site_metadata could not be resolved.", filename);
                    catalog.unrecoverable_errors.push(error);
                }
            }
        }

        Ok(catalog)
    }

    fn read_catalog_dir<R: Reporter>(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>
    ) -> Result<(), io::Error> {
        info!("Reading catalog directory {}", context.catalog_dir.display());

        let fair_dir = FairDir::read(
            context,
            &context.catalog_dir.clone(),
            processing
        )?;

        if fair_dir.artist_manifest.is_some() {
            let catalog_dir_display = context.catalog_dir.display();
            let message = format!("An artist.eno manifest may not be placed at the root of the catalog directory, however it was found there (at '{catalog_dir_display}'). Please move it into its own (artist) directory");
            self.dir_errors.push(message);
        }

        if fair_dir.defaults_manifest.is_some() {
            let catalog_dir_display = context.catalog_dir.display();
            let message = format!("A defaults.eno manifest may not be placed at the root of the catalog directory, however it was found there (at '{catalog_dir_display}'). Catalog-wide defaults can be specified in the catalog.eno manifest. Otherwise, please move it into its own directory");
            self.dir_errors.push(message);
        }

        if fair_dir.release_manifest.is_some() {
            let catalog_dir_display = context.catalog_dir.display();
            let message = format!("A release.eno manifest may not be placed at the root of the catalog directory, however it was found there (at '{catalog_dir_display}'). Please move it into its own (release) directory");
            self.dir_errors.push(message);
        }

        if fair_dir.track_manifest.is_some() {
            let catalog_dir_display = context.catalog_dir.display();
            let message = format!("A track.eno manifest may not be placed at the root of the catalog directory, however it was found there (at '{catalog_dir_display}'). Please move it into its own (track) directory");
            self.dir_errors.push(message);
        }

        if let Some(catalog_manifest) = &fair_dir.catalog_manifest {
            info!("Reading catalog manifest {}", catalog_manifest.display());

            read_catalog_manifest(
                cache,
                self,
                context,
                &fair_dir.path,
                catalog_manifest
            )?;
        }

        self.dirs = fair_dir.dirs
            .par_iter()
            .map(|dir_path| {
                CatalogSubdir::read(
                    cache,
                    context,
                    dir_path,
                    processing,
                    self.propagate()
                )
            })
            .collect::<Result<Vec<CatalogSubdir>, io::Error>>()?;

        Ok(())
    }

    /// Returns all multitracks/tracks on the catalog as atomically counted
    /// references (freely movable and cloneable across threads). Use
    /// [public_releases_arc] to get only multitracks/tracks that are not
    /// unlisted.
    pub fn releases_arc(&self) -> Vec<FlatReleaseArc> {
        fn recursively_append(
            catalog_subdir: &CatalogSubdir,
            flat_releases: &mut Vec<FlatReleaseArc>
        ) {
            match catalog_subdir {
                CatalogSubdir::Artist(_) |
                CatalogSubdir::Invalid(_) => (),
                CatalogSubdir::Group(catalog_group) => {
                    for dir in &catalog_group.dirs {
                        recursively_append(dir, flat_releases);
                    }
                }
                CatalogSubdir::Release(release) => {
                    let flat_release = FlatReleaseArc::Multitrack(Arc::clone(release));
                    flat_releases.push(flat_release);
                }
                CatalogSubdir::Track(track) => {
                    let flat_release = FlatReleaseArc::Track(Arc::clone(track));
                    flat_releases.push(flat_release);
                }
            }
        }

        let mut flat_releases = Vec::new();

        for dir in &self.dirs {
            recursively_append(dir, &mut flat_releases)
        }

        flat_releases
    }

    /// Returns all non-unlisted multitracks/tracks on the catalog as
    /// references (constrained to the current thread and catalog lifetime).
    /// Use [public_releases_arc] to get only multitracks/tracks that are not
    /// unlisted.
    pub fn releases_ref<'a>(&'a self) -> Vec<FlatReleaseRef<'a>> {
        fn recursively_append<'a>(
            catalog_subdir: &'a CatalogSubdir,
            flat_releases: &mut Vec<FlatReleaseRef<'a>>
        ) {
            match catalog_subdir {
                CatalogSubdir::Artist(_) |
                CatalogSubdir::Invalid(_) => (),
                CatalogSubdir::Group(catalog_group) => {
                    for dir in &catalog_group.dirs {
                        recursively_append(dir, flat_releases);
                    }
                }
                CatalogSubdir::Release(release) => {
                    let flat_release = FlatReleaseRef::Multitrack(&release);
                    flat_releases.push(flat_release);
                }
                CatalogSubdir::Track(track) => {
                    let flat_release = FlatReleaseRef::Track(&track);
                    flat_releases.push(flat_release);
                }
            }
        }

        let mut flat_releases = Vec::new();

        for dir in &self.dirs {
            recursively_append(dir, &mut flat_releases)
        }

        flat_releases
    }

    pub fn set_title(&mut self, title: String) {
        self.title = Some(title);
    }

    pub fn title(&self, context: &Context) -> String {
        // Preferably utilize an explicitly user-set title
        if let Some(catalog_title) = &self.title {
            return catalog_title.to_string()
        }

        // If an artist is associated with the index page, use its name as a
        // fallback title
        for artist in self.artists_ref() {
            if artist.index_page {
                return artist.name().to_string();
            }
        }

        // If a release or track is associated with the index page, use its
        // name as a fallback title
        for flat_release in self.releases_ref() {
            match flat_release {
                FlatReleaseRef::Multitrack(release) => {
                    if release.index_page {
                        return release.title();
                    }
                }
                FlatReleaseRef::Track(track) => {
                    if track.index_page {
                        return track.title();
                    }
                }
            }
        }

        // If nothing else is available, use the catalog directory name as
        // title, or if even that is missing somewhow, fall back
        // to "Faircamp"
        match context.catalog_dir.file_name() {
            Some(catalog_dir_name) => catalog_dir_name.to_string_lossy().to_string(),
            None => String::from("Faircamp")
        }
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
                if artist_a.name == artist_b.name {
                    let dir_a = &artist_a.source_dir.filesystem_relative();
                    let dir_b = &artist_b.source_dir.filesystem_relative();
                    let name = &artist_a.name();

                    let error = formatdoc!("
                        Two artists with the same name exist (which is not supported):

                        A) An artist in directory '{dir_a}' has the name '{name}'
                        B) An artist in directory '{dir_b}' also has the name '{name}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    errors.push(error);
                } else if artist_a.aliases
                    .iter()
                    .any(|alias| alias == artist_b.name())
                {
                    let dir_a = &artist_a.source_dir.filesystem_relative();
                    let dir_b = &artist_b.source_dir.filesystem_relative();
                    let name = &artist_b.name();

                    let error = formatdoc!("
                        An artist with the same name as another artists's alias exists (which is not supported):

                        A) An artist in directory '{dir_b}' has the name '{name}'
                        B) An artist in directory '{dir_a}' has a matching alias '{name}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    errors.push(error);
                } else if artist_b.aliases
                    .iter()
                    .any(|alias| alias == artist_a.name())
                {
                    let dir_a_display = &artist_a.source_dir.filesystem_relative();
                    let dir_b_display = &artist_b.source_dir.filesystem_relative();
                    let name = &artist_a.name();

                    let error = formatdoc!("
                        An artist with the same name as another artists's alias exists (which is not supported):

                        A) An artist in directory '{dir_a_display}' has the name '{name}'
                        B) An artist in directory '{dir_b_display}' has a matching alias '{name}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    errors.push(error);
                } else if let Some(alias) = artist_a.aliases
                    .iter()
                    .find(|alias_a|
                        artist_b.aliases
                            .iter()
                            .any(|alias_b| alias_b == *alias_a)
                    )
                {
                    let dir_a = &artist_a.source_dir.filesystem_relative();
                    let dir_b = &artist_b.source_dir.filesystem_relative();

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
                    PermalinkUsage::Release { release, .. } => format!("release '{}'", release.title()),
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

        for flat_release in &self.releases_arc() {
            match flat_release {
                FlatReleaseArc::Multitrack(release) => {
                    let permalink = release.permalink();

                    if let Some(previous_usage) = used_permalinks.get(&permalink.value) {
                        let generated_or_assigned = permalink.generated_or_assigned_str();
                        let title = release.title();
                        let previous_usage_formatted = previous_usage.as_string();
                        let release_dir = release.source_dir.filesystem_relative();
                        let value = &permalink.value;

                        let error = formatdoc!("
                            Two permalinks are in conflict (= two different pages are competing for the same URL):

                            A) The release '{title}' from directory '{release_dir}' has the {generated_or_assigned} permalink '{value}'
                            B) {previous_usage_formatted}

                            {PERMALINK_CONFLICT_RESOLUTION_HINT}
                        ");

                        errors.push(error);
                    } else {
                        let usage = PermalinkUsage::Release {
                            permalink: permalink.clone(),
                            release: Arc::clone(release)
                        };

                        if permalink.generated {
                            add_generated_usage(&usage);
                        }

                        used_permalinks.insert(permalink.value, usage);
                    }

                    for track in release.tracks_arc() {
                        let permalink = track.permalink(Some(release));

                        if let Some(previous_usage) = used_permalinks.get(&permalink.value) {
                            let generated_or_assigned = permalink.generated_or_assigned_str();
                            let title = track.title();
                            let previous_usage_formatted = previous_usage.as_string();
                            let track_dir = track.source_dir.filesystem_relative();
                            let value = &permalink.value;

                            let error = formatdoc!("
                                Two permalinks are in conflict (= two different pages are competing for the same URL):

                                A) The track '{title}' from directory '{track_dir}' has the {generated_or_assigned} permalink '{value}'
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
                FlatReleaseArc::Track(track) => {
                    let permalink = track.permalink(None);

                    if let Some(previous_usage) = used_permalinks.get(&permalink.value) {
                        let generated_or_assigned = permalink.generated_or_assigned_str();
                        let title = track.title();
                        let previous_usage_formatted = previous_usage.as_string();
                        let track_dir = track.source_dir.filesystem_relative();
                        let value = &permalink.value;

                        let error = formatdoc!("
                            Two permalinks are in conflict (= two different pages are competing for the same URL):

                            A) The track '{title}' from directory '{track_dir}' has the {generated_or_assigned} permalink '{value}'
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
                    PermalinkUsage::Release { .. } => PERMALINK_CONFLICT_RESOLUTION_HINT,
                    PermalinkUsage::Track { .. } => PERMALINK_CONFLICT_RESOLUTION_HINT
                };

                // TODO: Augment with source_dir information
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
                // TODO: Here and below attach to some "recommendations" Vec on Catalog?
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

    pub fn write_manifest(&self, context: &Context) -> Result<(), UpdateError> {
        if !self.manifest_errors.is_empty() {
            return Err(UpdateError::InvalidManifest);
        }

        let mut eno = String::new();

        if let Some(base_url) = &self.base_url {
            eno.push_str(&format!("base_url: {base_url}\n"));
        }

        if !self.clean_urls {
            eno.push_str("disable_clean_urls\n");
        }

        if let Some(title) = &self.title {
            eno.push_str(&format!("title: {title}\n"));
        }

        // TODO: Add other fields

        let manifest_path = context.catalog_dir.join("catalog.eno");

        fs::write(manifest_path, eno)?;

        Ok(())
    }
}
