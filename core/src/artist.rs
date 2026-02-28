// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::io;
use std::sync::{Arc, Mutex};

use log::info;

use crate::{
    Cache,
    Context,
    DescribedImage,
    FairDir,
    Feeds,
    IdleSubdir,
    ImageView,
    Link,
    Permalink,
    PodcastPropagatingIn,
    Processing,
    PropagatingIn,
    Propagation,
    Reporter,
    SourceDir,
    ThemePropagatingIn,
    UpdateError
};

use crate::manifest::read_artist_manifest;
use crate::pick_best_cover_image;

#[derive(Clone, Debug)]
pub struct Artist {
    /// If an artist is found on a release/track under one of their aliases,
    /// their alias name on that release/track stays unaltered, but the
    /// artist is, and remains, mapped to that release/track throughout.
    pub aliases: Vec<String>,
    pub copy_link: PropagatingIn<bool>,
    pub dir_errors: Vec<String>,
    pub dirs: Vec<IdleSubdir>,
    /// This is only set when an external_page option is specified for an
    /// artist in a manifest. Its presence indicates that we don't generate
    /// an internal (featured) artist page, but instead link to the artist on
    /// an external page.
    pub external_page: Option<String>,
    /// If an artist is found on a release/track under one of their false
    /// aliases, their false alias on that release/track is replaced with
    /// their regular artist name during preprocessing/building (and consequently
    /// the artist is, and remains, mapped to that release/track throughout.
    /// Note that multiple artists can replace a single, shared false alias,
    /// for instance: "Alice feat. Bob" can be a false alias for both Alice and
    /// Bob, turning one false release/track artist ("Alice feat. Bob") into
    /// two ("Alice", "Bob").
    pub false_aliases: Vec<String>,
    /// While reading the catalog we annotate artists who are featured
    /// (i.e. get their own page) with this flag. This helps us to correctly
    /// link to their pages where needed.
    pub featured: bool,
    pub feeds: PropagatingIn<Feeds>,
    pub image: Option<DescribedImage>,
    pub index_page: bool,
    pub internal_page: bool,
    pub links: Vec<Link>,
    /// Whether an m3u playlist should be generated and provided for this artist
    pub m3u: PropagatingIn<bool>,
    pub manifest_errors: Vec<String>,
    pub more: Option<String>,
    /// Optional override label for the button that (by default) says "More" on the
    /// artist page and points to additional long-form content for the artist.
    pub more_label: PropagatingIn<Option<String>>,
    pub name: Option<String>,
    pub offline: bool,
    pub permalink: Option<Permalink>,
    pub podcast: PodcastPropagatingIn,
    pub searchable: bool,
    /// Relative path of the artist directory in the catalog directory
    /// (for instance used to augment permalink conflict errors with
    /// additional info for resolving the conflict).
    pub source_dir: SourceDir,
    pub synopsis: Option<String>,
    pub theme: ThemePropagatingIn,
    pub unlisted: bool
}

impl Artist {
    pub fn dir_name(&self) -> &str {
        self.source_dir.last_component_unchecked()
    }

    pub fn new(
        propagation: Propagation,
        source_dir: SourceDir
    ) -> Artist {
        Artist {
            aliases: Vec::new(),
            copy_link: propagation.copy_link.into(),
            dir_errors: Vec::new(),
            dirs: Vec::new(),
            external_page: None,
            false_aliases: Vec::new(),
            featured: false,
            feeds: propagation.feeds.into(),
            image: None,
            // TODO: Expose through manifest(s)
            index_page: false,
            // TODO: Expose through manifest(s)
            internal_page: true,
            links: Vec::new(),
            m3u: propagation.m3u.into(),
            manifest_errors: Vec::new(),
            more: None,
            more_label: propagation.more_label.into(),
            name: None,
            // TODO: Expose through manifest(s)
            offline: false,
            permalink: None,
            podcast: propagation.podcast.into(),
            // TODO: Expose through manifest(s)
            searchable: false,
            source_dir,
            synopsis: None,
            theme: propagation.theme.into(),
            unlisted: false
        }
    }

    pub fn name(&self) -> &str {
        match &self.name {
            Some(name) => name,
            None => self.source_dir.last_component_unchecked()
        }
    }

    /// Returns either the manually specified permalink from the manifest, or
    /// a permalink dynamically generated from the name
    pub fn permalink(&self) -> Permalink {
        match &self.permalink {
            Some(permalink) => permalink.clone(),
            None => {
                Permalink::generate(&self.name())
            }
        }
    }

    pub fn read_dir<R: Reporter>(
        cache: &Mutex<Cache>,
        context: &Context,
        fair_dir: FairDir,
        processing: &Processing<R>,
        propagation: Propagation
    ) -> Result<Arc<Artist>, io::Error> {
        let source_dir = SourceDir::from_absolute_path(context, &fair_dir.path);

        let mut artist = Artist::new(propagation, source_dir);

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
        )?;

        if artist.image.is_none() && !fair_dir.image_files.is_empty() {
            // Process bare image paths into ImageRc representations
            let images: Vec<ImageView> = fair_dir.image_files
                .into_iter()
                .map(|image_path| {
                    let path_relative_to_catalog = image_path.strip_prefix(&context.catalog_dir).unwrap();

                    info!("Reading image {}", path_relative_to_catalog.display());

                    cache.lock().unwrap().get_or_create_image(context, path_relative_to_catalog)
                })
                .collect();

            artist.image = pick_best_cover_image(&images);
        }

        // TODO: Here we used to "imperatively" warn about a missing image
        // description, now we need to do it afterwards. Check if we already
        // do, otherwise implement.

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

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        context: &Context,
        processing: &Processing<R>,
        source_dir: &SourceDir
    ) -> Result<(), io::Error> {
        if source_dir.is_direct_descendant_of(&self.source_dir) {
            // Add/replace a direct descendant of the artist dir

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
            // Update a deeper descendant of the artist dir
            if let Some(idle_subdir) = self.dirs
                .iter_mut()
                .find(|idle_subdir| source_dir.starts_with(idle_subdir.source_dir()))
            {
                idle_subdir.update_descendant_from_filesystem(
                    context,
                    processing,
                    source_dir
                )?;
            }
        }

        Ok(())
    }

    pub fn write_manifest(&self, context: &Context) -> Result<(), UpdateError> {
        if !self.manifest_errors.is_empty() {
            return Err(UpdateError::InvalidManifest);
        }

        let mut eno = String::new();

        if let Some(name) = &self.name {
            eno.push_str(&format!("name: {name}\n"));
        }

        if self.offline {
            eno.push_str("offline\n");
        }

        if self.unlisted {
            eno.push_str("unlisted\n");
        }


        // TODO: Add other fields

        let manifest_path = context.catalog_dir
            .join(self.source_dir.filesystem_relative())
            .join("artist.eno");

        fs::write(manifest_path, eno)?;

        Ok(())
    }
}
