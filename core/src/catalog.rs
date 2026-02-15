// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use indoc::{formatdoc, indoc};
use log::info;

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
    Extra,
    ExtraDownloads,
    FairDir,
    Favicon,
    Feeds,
    FileMeta,
    IdleSubdir,
    ImageRcView,
    Link,
    Locale,
    NonPropagatingOut,
    Origin,
    PermalinkUsage,
    PodcastPropagatingOut,
    Price,
    Propagation,
    PropagatingOut,
    Release,
    ReleaseGroup,
    ReleaseSubdir,
    SiteAsset,
    SiteMetadata,
    SitePropagatingProps,
    SiteUrl,
    StreamingQuality,
    TagAgenda,
    ThemePropagatingOut,
    Track,
    TrackNumbering,
    ValidDir
};
use crate::manifest::{
    read_artist_manifest,
    read_catalog_manifest,
    read_catalog_group_manifest,
    read_release_manifest,
    read_release_group_manifest,
    read_track_manifest
};

const PERMALINK_CONFLICT_RESOLUTION_HINT: &str = "In order to resolve the conflict, explicitly specify non-conflicting permalinks for all involved artists/releases through manifests using the 'permalink: example' option.";

#[derive(Debug)]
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
    title: Option<String>,
    pub track_download_access: PropagatingOut<DownloadAccess>,
    pub track_download_formats: PropagatingOut<Vec<DownloadFormat>>,
    pub track_extra_downloads: PropagatingOut<bool>,
    pub track_price: PropagatingOut<Price>,
    pub track_numbering: PropagatingOut<TrackNumbering>,
    pub unlock_info: PropagatingOut<Option<String>>,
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

/// Gets passed the images found in a release directory. Checks against a few
/// hardcoded filenames (the usual suspects) to determine which image is most
/// likely to be the intended release cover image.
fn pick_best_cover_image(images: &[ImageRcView]) -> Option<DescribedImage> {
    let mut cover_candidate_option: Option<(usize, &ImageRcView)> = None;

    for image in images {
        let priority = match image
            .file_meta
            .path.file_stem().unwrap().to_str().unwrap().to_lowercase().as_str() {
            "cover" => 1,
            "front" => 2,
            "album" => 3,
            _ => 4
        };

        if let Some(cover_candidate) = &cover_candidate_option {
            if priority < cover_candidate.0 {
                cover_candidate_option = Some((priority, image));
            }
        } else {
            cover_candidate_option = Some((priority, image));
        }
    }

    cover_candidate_option
        .map(|cover_candidate| DescribedImage::new(None, cover_candidate.1.clone()))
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
                CatalogSubdir::Invalid(error) => {
                    errors.push(error.clone());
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
                            ReleaseSubdir::Invalid(error) => {
                                errors.push(error.clone());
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

    pub fn read(
        cache: &mut Cache,
        context: &Context
    ) -> Result<Catalog, ()> {
        let mut catalog = Catalog::new();

        catalog.read_catalog_dir(cache, context);

        if let Err(errors) = catalog.detect_artist_name_collisions() {
            for error in errors {
                // TODO: Attach to catalog (as "unrecoverable errors"?) and fail outside of read()?
                eprintln!("{error}");
            }

            warn!("The build has been aborted because artist name/alias collisions were found, this kind of error needs to be resolved and cannot be ignored.");
            return Err(());
        }

        // TODO: We might want an own catalog.permalink_conflict_errors (or so) property
        //       so we can nicely provide these through the interface
        //       (Sidenote: permalinks are actually a "web-scoped" property in a potential
        //       scope-based property system, as in "web:permalink"/"web.permalink". Of course
        //       they could also happen to be fitting unique key properties for some other
        //       target, but it's somewhat coincidental then).
        if let Err(errors) = catalog.validate_permalinks() {
            for error in errors {
                // TODO: Attach to catalog (as "unrecoverable errors"?) and fail outside of read()?
                eprintln!("{error}");
            }

            warn!("The build has been aborted because permalink conflicts were found, this kind of error needs to be resolved and cannot be ignored.");
            return Err(());
        }

        if let Some(site_metadata) = &mut catalog.site_metadata {
            if let Err(missing_filenames) = site_metadata.resolve_filename_references(&catalog.site_assets) {
                for filename in &missing_filenames {
                    // TODO: Attach to catalog (as "unrecoverable errors"?) and fail outside of read()?
                    error!("The filename reference {{{}}} inside site_metadata could not be resolved.", filename)
                }

                warn!("The build has been aborted because {} filenames in site_metadata could not be resolved, this kind of error needs to be resolved and cannot be ignored.", missing_filenames.len());
                return Err(());
            }
        }

        Ok(catalog)
    }

    fn read_artist_dir(
        &mut self,
        cache: &mut Cache,
        context: &Context,
        fair_dir: FairDir,
        propagation: Propagation
    ) -> Arc<Artist> {
        let dir_name = fair_dir.path.file_name().unwrap().to_string_lossy().to_string();

        let artist_dir_relative_to_catalog = fair_dir.path
            .strip_prefix(&context.catalog_dir)
            .unwrap()
            .to_path_buf();

        let mut artist = Artist::new(
            dir_name,
            propagation,
            artist_dir_relative_to_catalog
        );

        if !fair_dir.audio_files.is_empty() {
            let error = format!("Audio files were encountered in the artist directory '{}' but will be ignored - if you meant to create a release, move these audio files to a separate directory", fair_dir.path.display());
            artist.dir_errors.push(error);
        }

        let artist_manifest = fair_dir.artist_manifest.as_ref().unwrap();

        info!("Reading artist manifest {}", artist_manifest.display());

        read_artist_manifest(
            &mut artist,
            cache,
            context,
            &fair_dir.path,
            artist_manifest
        );

        if artist.image.is_none() && !fair_dir.image_files.is_empty() {
            // Process bare image paths into ImageRc representations
            let images: Vec<ImageRcView> = fair_dir.image_files
                .into_iter()
                .map(|image_path| {
                    let path_relative_to_catalog = image_path.strip_prefix(&context.catalog_dir).unwrap();

                    info!("Reading image {}", path_relative_to_catalog.display());

                    cache.get_or_create_image(context, path_relative_to_catalog)
                })
                .collect();

            artist.image = pick_best_cover_image(&images);
        }

        // TODO: Here we used to "imperatively" warn about a missing image
        // description, now we need to do it afterwards. Check if we already
        // do, otherwise implement.

        for dir_path in &fair_dir.dirs {
            let idle_subdir = Catalog::read_idle_subdir(
                context,
                dir_path
            );

            artist.dirs.push(idle_subdir);
        }

        Arc::new(artist)
    }

    fn read_catalog_dir(
        &mut self,
        cache: &mut Cache,
        context: &Context
    ) {
        info!("Reading catalog directory {}", context.catalog_dir.display());

        let fair_dir = FairDir::read(context, &context.catalog_dir.clone());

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
            );
        }

        for dir_path in &fair_dir.dirs {
            let directory = self.read_catalog_subdir(
                cache,
                context,
                dir_path,
                self.propagate()
            );

            self.dirs.push(directory);
        }
    }

    fn read_catalog_group_dir(
        &mut self,
        cache: &mut Cache,
        context: &Context,
        fair_dir: FairDir,
        propagation: Propagation
    ) -> Arc<CatalogGroup> {
        Arc::new_cyclic(|weak| {
            let mut catalog_group = CatalogGroup::new(propagation);

            // TODO: Here and elseswhere clean up/merge "defaults" vs "group"
            // manifest terminology/model.
            if let Some(defaults_manifest) = &fair_dir.defaults_manifest {
                info!("Reading catalog group manifest {}", defaults_manifest.display());

                read_catalog_group_manifest(
                    cache,
                    context,
                    &mut catalog_group,
                    &fair_dir.path,
                    defaults_manifest
                );
            }

            for dir_path in &fair_dir.dirs {
                let catalog_subdir = self.read_catalog_subdir(
                    cache,
                    context,
                    dir_path,
                    catalog_group.propagate(&Origin::CatalogGroup(weak.clone()))
                );

                catalog_group.dirs.push(catalog_subdir);
            }

            catalog_group
        })
    }

    fn read_catalog_subdir(
        &mut self,
        cache: &mut Cache,
        context: &Context,
        path: &Path,
        propagation: Propagation
    ) -> CatalogSubdir {
        let fair_dir = FairDir::read(context, path);

        if fair_dir.catalog_manifest.is_some() {
            let error = format!("A catalog.eno manifest may only be placed at the root of the catalog directory, however it was found in a subdirectory (at '{}'). Please move it to the folder '{}'", path.display(), context.catalog_dir.display());
            return CatalogSubdir::Invalid(error);
        }

        if fair_dir.multiple_manifests() {
            let error = format!("A directory in a faircamp catalog may only ever contain an artist.eno, defaults.eno, release.eno or track.eno manifest (one of them), but the directory '{}' contains more than one. The directory will be ignored until this is resolved.", path.display());
            return CatalogSubdir::Invalid(error);
        }

        if fair_dir.artist_manifest.is_some() {
            let artist = self.read_artist_dir(
                cache,
                context,
                fair_dir,
                propagation
            );

            return CatalogSubdir::Artist(artist);
        }

        if fair_dir.release_manifest.is_some() {
            let release = self.read_release_dir(
                cache,
                context,
                fair_dir,
                propagation
            );

            return CatalogSubdir::Release(release);
        }

        if fair_dir.track_manifest.is_some() {
            let track = self.read_track_dir(
                cache,
                context,
                fair_dir,
                propagation
            );

            return CatalogSubdir::Track(track);
        }

        if !fair_dir.audio_files.is_empty() {
            if fair_dir.defaults_manifest.is_some() {
                let error = format!("A directory containing audio files may not contain a defaults.eno manifest. The directory will be ignored until this is resolved.");
                return CatalogSubdir::Invalid(error);
            }

            if fair_dir.audio_files.len() == 1 {
                let track = self.read_track_dir(
                    cache,
                    context,
                    fair_dir,
                    propagation
                );

                return CatalogSubdir::Track(track);
            } else {
                let release = self.read_release_dir(
                    cache,
                    context,
                    fair_dir,
                    propagation
                );

                return CatalogSubdir::Release(release);
            }
        }

        let catalog_group = self.read_catalog_group_dir(
            cache,
            context,
            fair_dir,
            propagation
        );

        CatalogSubdir::Group(catalog_group)
    }

    fn read_idle_subdir(
        context: &Context,
        path: &Path
    ) -> IdleSubdir {
        let fair_dir = FairDir::read(context, path);

        if fair_dir.any_manifest() {
            let error = format!("A directory nested inside an artist or track directory may not contain any manifest.");
            return IdleSubdir::Invalid(error);
        }

        if !fair_dir.audio_files.is_empty() {
            let error = format!("A directory nested inside an artist or track directory may not contain audio files.");
            return IdleSubdir::Invalid(error);
        }

        let mut valid_dir = ValidDir::new();

        for dir_path in &fair_dir.dirs {
            let idle_subdir = Catalog::read_idle_subdir(context, dir_path);
            valid_dir.dirs.push(idle_subdir);
        }

        IdleSubdir::Valid(valid_dir)
    }

    fn read_release_dir(
        &mut self,
        cache: &mut Cache,
        context: &Context,
        fair_dir: FairDir,
        propagation: Propagation
    ) -> Arc<Release> {
        Arc::new_cyclic(|weak| {
            let origin = Origin::Release(weak.clone());

            let release_dir_relative_to_catalog = fair_dir.path
                .strip_prefix(&context.catalog_dir)
                .unwrap()
                .to_path_buf();

            let mut release = Release::new(
                propagation,
                release_dir_relative_to_catalog.clone()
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
                let release_subdir = self.read_release_subdir(
                    cache,
                    context,
                    dir_path,
                    release.propagate(&origin)
                );

                release.dirs.push(release_subdir);
            }

            for audio_path in &fair_dir.audio_files {
                let mut track = Track::new(
                    release.propagate(&origin),
                    release_dir_relative_to_catalog.clone()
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

                match cache.get_or_create_audio_view(
                    context,
                    path_relative_to_catalog,
                    &extension
                ) {
                    Ok(audio_view) => {
                        track.audio_view = Some(audio_view);
                    }
                    Err(err) => {
                        let error = format!("Encountered a decoding error for track '{}' ({err})", path_relative_to_catalog.display());
                        // TODO: In this case there is no directory at all(maybe a
                        // more generic name for these other errors would be
                        // better?)
                        track.dir_errors.push(error);
                        continue;
                    }
                }

                release.dirless_tracks.push(Arc::new(track));
            }

            // Process bare image paths into ImageRc representations
            let images: Vec<ImageRcView> = fair_dir.image_files
                .into_iter()
                .map(|image_path| {
                    let path_relative_to_catalog = image_path.strip_prefix(&context.catalog_dir).unwrap();

                    info!("Reading image {}", path_relative_to_catalog.display());

                    cache.get_or_create_image(context, path_relative_to_catalog)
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

            release
        })
    }

    fn read_release_subdir(
        &mut self,
        cache: &mut Cache,
        context: &Context,
        path: &Path,
        propagation: Propagation
    ) -> ReleaseSubdir {
        let fair_dir = FairDir::read(context, path);

        if fair_dir.multiple_manifests() {
            let error = format!("A directory in a faircamp catalog may only ever contain one type of manifest, but the directory '{}' contains more than one. The directory will be ignored until this is resolved.", path.display());
            return ReleaseSubdir::Invalid(error);
        }

        if fair_dir.audio_files.len() == 1 || fair_dir.track_manifest.is_some() {
            let track = self.read_track_dir(
                cache,
                context,
                fair_dir,
                propagation
            );

            ReleaseSubdir::Track(track)
        } else {
            let release_group = Arc::new_cyclic(|weak| {
                let mut release_group = ReleaseGroup::new(propagation);

                if let Some(defaults_manifest) = &fair_dir.defaults_manifest {
                    info!("Reading defaults manifest {}", defaults_manifest.display());

                    read_release_group_manifest(
                        cache,
                        context,
                        &fair_dir.path,
                        defaults_manifest,
                        &mut release_group
                    );
                }

                for dir_path in &fair_dir.dirs {
                    let release_subdir = self.read_release_subdir(
                        cache,
                        context,
                        dir_path,
                        release_group.propagate(&Origin::ReleaseGroup(weak.clone()))
                    );

                    release_group.dirs.push(release_subdir);
                }

                release_group
            });

            ReleaseSubdir::Group(release_group)
        }
    }

    fn read_track_dir(
        &mut self,
        cache: &mut Cache,
        context: &Context,
        fair_dir: FairDir,
        propagation: Propagation
    ) -> Arc<Track> {
        let track_dir_relative_to_catalog = fair_dir.path
            .strip_prefix(&context.catalog_dir)
            .unwrap()
            .to_path_buf();

        let mut track = Track::new(propagation, track_dir_relative_to_catalog.clone());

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
            let error = format!("Encountered multiple audio files in track directory '{}', but only one can be provided", track_dir_relative_to_catalog.display());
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

            match cache.get_or_create_audio_view(
                context,
                path_relative_to_catalog,
                &extension
            ) {
                Ok(audio_view) => {
                    {
                        let audio = audio_view.borrow();
                        for download_format in track.download_formats.resolved() {
                            if download_format.is_lossless(audio.format_family) &&
                                !audio.format_family.is_lossless()
                            {
                                let path_display = audio_view.file_meta.path.display();
                                let error = format!("Track {path_display} comes from a lossy source format, offering it in a lossless download format is somewhat wasteful and misleading to those who will download it.");
                                track.dir_errors.push(error);
                            }
                        }
                    }

                    track.audio_view = Some(audio_view);
                }
                Err(err) => {
                    let error = format!("Encountered a decoding error for track '{}' ({err})", path_relative_to_catalog.display());
                    track.dir_errors.push(error);
                }
            }
        }

        // Process bare image paths into ImageRc representations
        let images: Vec<ImageRcView> = fair_dir.image_files
            .into_iter()
            .map(|image_path| {
                let path_relative_to_catalog = image_path.strip_prefix(&context.catalog_dir).unwrap();

                // TODO: Here and elsewhere reconsider if we *really* need
                // these log entries at all. These are very basic procedures
                // in the whole process and logging at these points has been
                // needed next to never (and can still be added on specific
                // ocassions).
                info!("Reading image {}", path_relative_to_catalog.display());

                cache.get_or_create_image(context, path_relative_to_catalog)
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
            if let Some(ref described_image) = &track.cover {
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
            let idle_subdir = Catalog::read_idle_subdir(context, dir_path);
            track.dirs.push(idle_subdir);
        }

        Arc::new(track)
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
                return artist.name.clone();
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
                    let dir_a_display = &artist_a.source_dir.display();
                    let dir_b_display = &artist_b.source_dir.display();
                    let name = &artist_a.name;

                    let error = formatdoc!("
                        Two artists with the same name exist (which is not supported):

                        A) An artist in directory '{dir_a_display}' has the name '{name}'
                        B) An artist in directory '{dir_b_display}' also has the name '{name}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    errors.push(error);
                } else if artist_a.aliases
                    .iter()
                    .any(|alias| *alias == artist_b.name)
                {
                    let dir_a_display = &artist_a.source_dir.display();
                    let dir_b_display = &artist_b.source_dir.display();
                    let name = &artist_b.name;

                    let error = formatdoc!("
                        An artist with the same name as another artists's alias exists (which is not supported):

                        A) An artist in directory '{dir_b_display}' has the name '{name}'
                        B) An artist in directory '{dir_a_display}' has a matching alias '{name}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    errors.push(error);
                } else if artist_b.aliases
                    .iter()
                    .any(|alias| *alias == artist_a.name)
                {
                    let dir_a_display = &artist_a.source_dir.display();
                    let dir_b_display = &artist_b.source_dir.display();
                    let name = &artist_a.name;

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
                    let dir_a_display = &artist_a.source_dir.display();
                    let dir_b_display = &artist_b.source_dir.display();

                    let error = formatdoc!("
                        Two artists with the same alias exist (which is not supported):

                        A) An artist in directory '{dir_a_display}' has the alias '{alias}'
                        B) An artist in directory '{dir_b_display}' also has the alias '{alias}'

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
                    PermalinkUsage::Artist { artist, .. } => format!("artist '{}'", artist.name),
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
                        let release_dir = release.source_dir.display();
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
                            let track_dir = track.source_dir.display();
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
                        let track_dir = track.source_dir.display();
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
                let name = &artist.name;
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
                warn!("The {} has no user-assigned permalink, it is recommended to assign one.", first);
            }
            (Some(first), Some(second), None, 0) => {
                warn!("The {} and the {} have no user-assigned permalinks, it is recommended to assign some.", first, second);
            }
            (Some(first), Some(second), Some(third), 0) => {
                warn!("The {}, the {} and the {} have no user-assigned permalinks, it is recommended to assign some.", first, second, third);
            }
            (Some(first), Some(second), Some(third), further) => {
                warn!("The {}, the {}, the {} and {} other things have no user-assigned permalinks, it is recommended to assign some.", first, second, third, further);
            }
            _ => unreachable!()
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}
