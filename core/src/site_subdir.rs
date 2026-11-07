// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::{Arc, Mutex};

use faircamp_util::ffs;
use faircamp_util::deduplicate_filestem;

use crate::{
    Artist,
    Cache,
    Catalog,
    Context,
    FairDir,
    GetAny,
    InvalidDir,
    Multitrack,
    Processing,
    Reporter,
    SiteCheck,
    SiteDefaultChains,
    SiteGroup,
    SourcePath,
    Track,
    TrackGroup,
    UpdateError
};

/// Represents a directory on the file system inside the site directory.
/// This usually coincides with the directory containing either an artist,
/// release or track. Otherwise it's a "folder", a directory just used for
/// organizational purposes.
#[derive(Clone, Debug)]
pub enum SiteSubdir {
    Artist(Arc<Artist>),
    Catalog(Arc<Catalog>),
    /// No defaults or anything, just grouping
    Group(Arc<SiteGroup>),
    /// An invalid state like artist.eno and multitrack.eno manifests in the same
    /// directory, or site.eno outside of the root directory
    Invalid(Arc<InvalidDir>),
    Multitrack(Arc<Multitrack>),
    Track(Arc<Track>)
}

impl SiteSubdir {
    /// Collect errors on entities throughout the site subdir
    pub fn check(&self, site_check: &mut SiteCheck) {
        match self {
            SiteSubdir::Artist(artist) => artist.check(site_check),
            SiteSubdir::Catalog(catalog) => catalog.check(site_check),
            SiteSubdir::Group(site_group) => site_group.check(site_check),
            SiteSubdir::Invalid(invalid_dir) => invalid_dir.check(site_check),
            SiteSubdir::Multitrack(multitrack) => multitrack.check(site_check),
            SiteSubdir::Track(track) => track.check(site_check),
        }
    }

    pub fn get_any(&self, source_path: &SourcePath) -> Option<GetAny> {
        match self {
            SiteSubdir::Artist(artist) => {
                if artist.source_path == *source_path {
                    return Some(GetAny::Artist(Arc::clone(&artist)));
                } else if source_path.starts_with(&artist.source_path) {
                    return artist.dirs
                        .iter()
                        .find_map(|idle_subdir| idle_subdir.get_any(source_path));
                }
            }
            SiteSubdir::Catalog(catalog) => {
                if catalog.source_path == *source_path {
                    return Some(GetAny::Catalog(Arc::clone(&catalog)));
                } else if source_path.starts_with(&catalog.source_path) {
                    return catalog.dirs
                        .iter()
                        .find_map(|idle_subdir| idle_subdir.get_any(source_path));
                }
            }
            SiteSubdir::Invalid(invalid_dir) => {
                if invalid_dir.source_path == *source_path {
                    return Some(GetAny::InvalidDir(Arc::clone(&invalid_dir)));
                } else {
                    // We don't track subdirs of an invalid dir, so this is a dead end
                }
            }
            SiteSubdir::Group(site_group) => {
                if site_group.source_path == *source_path {
                    return Some(GetAny::SiteGroup(Arc::clone(&site_group)));
                } else if source_path.starts_with(&site_group.source_path) {
                    return site_group.dirs
                        .iter()
                        .find_map(|site_subdir| site_subdir.get_any(source_path));
                }
            }
            SiteSubdir::Multitrack(multitrack) => {
                if multitrack.source_path == *source_path {
                    return Some(GetAny::Multitrack(Arc::clone(&multitrack)));
                } else if source_path.starts_with(&multitrack.source_path) {
                    for track in &multitrack.dirless_tracks {
                        if track.source_path == *source_path {
                            return Some(GetAny::Track(Arc::clone(&track)));
                        }
                    }

                    return multitrack.dirs
                        .iter()
                        .find_map(|multitrack_subdir| multitrack_subdir.get_any(source_path));
                }
            }
            SiteSubdir::Track(track) => {
                if track.source_path == *source_path {
                    return Some(GetAny::Track(Arc::clone(&track)));
                } else if source_path.starts_with(&track.source_path) {
                    return track.dirs
                        .iter()
                        .find_map(|idle_subdir| idle_subdir.get_any(source_path));
                }
            }
        }

        None
    }

    pub fn propagate_default_chains(
        &mut self,
        default_chains: &SiteDefaultChains
    ) -> Option<Result<Arc<SiteGroup>, UpdateError>> {
        match self {
            SiteSubdir::Artist(artist) => {
                let mut artist_mut = (**artist).clone();
                artist_mut.default_chains = default_chains.artist.clone();
                *artist = Arc::new(artist_mut);
            }
            SiteSubdir::Catalog(catalog) => {
                let mut catalog_mut = (**catalog).clone();
                catalog_mut.default_chains = default_chains.catalog.clone();
                *catalog = Arc::new(catalog_mut);
            }
            SiteSubdir::Group(site_group) => {
                let mut site_group_mut = (**site_group).clone();
                site_group_mut.propagate_default_chains(Some(default_chains));
                *site_group = Arc::new(site_group_mut);
            }
            SiteSubdir::Invalid(_) => { }
            SiteSubdir::Multitrack(multitrack) => {
                let mut multitrack_mut = (**multitrack).clone();
                multitrack_mut.propagate_default_chains(Some(&default_chains));
                *multitrack = Arc::new(multitrack_mut);
            }
            SiteSubdir::Track(track) => {
                let mut track_mut = (**track).clone();
                track_mut.default_chains = default_chains.track.clone();
                *track = Arc::new(track_mut);
            }
        }

        None
    }

    pub fn read<R: Reporter>(
        cache: &Mutex<Cache>,
        context: &Context,
        path: &Path,
        processing: &Processing<R>,
        site_defaults: SiteDefaultChains
    ) -> Result<SiteSubdir, ffs::Error> {
        let fair_dir = FairDir::read(
            context,
            path,
            processing
        )?;

        let manifests_error = if fair_dir.site_manifest.is_some() {
            let site_dir_display = context.site_dir.display();
            Some(format!("A site.eno manifest may only be placed at the root of the site directory. Please move it to this directory ({site_dir_display})."))
        } else if fair_dir.multiple_manifests() {
            Some(String::from("Any directory in a faircamp site directory hierarchy may only ever contain one type of manifest, but this one contains more than one. Please put each into its own directory."))
        } else {
            None
        };

        if let Some(error) = manifests_error {
            let source_path = fair_dir.source_path(context);
            let invalid_dir = InvalidDir::new(error, source_path);

            return Ok(SiteSubdir::Invalid(Arc::new(invalid_dir)));
        }

        if fair_dir.artist_manifest.is_some() {
            let artist = Artist::read_dir(
                site_defaults.artist,
                cache,
                context,
                fair_dir,
                processing
            )?;

            return Ok(SiteSubdir::Artist(artist));
        }

        if fair_dir.catalog_manifest.is_some() {
            let catalog = Catalog::read_dir(
                cache,
                context,
                site_defaults.catalog,
                fair_dir,
                processing
            )?;

            return Ok(SiteSubdir::Catalog(catalog));
        }

        if fair_dir.multitrack_manifest.is_some() {
            let multitrack = Multitrack::read_dir(
                cache,
                context,
                fair_dir,
                processing,
                site_defaults
            )?;

            return Ok(SiteSubdir::Multitrack(multitrack));
        }

        if fair_dir.track_manifest.is_some() {
            let track = Track::read_track_dir(
                cache,
                context,
                site_defaults.track,
                fair_dir,
                processing
            )?;

            return Ok(SiteSubdir::Track(track));
        }

        if !fair_dir.audio_files.is_empty() {
            if fair_dir.defaults_manifest.is_some() {
                let source_path = fair_dir.source_path(context);
                let error = format!("A directory containing audio files may not contain a defaults.eno manifest. The directory will be ignored until this is resolved.");

                let invalid_dir = InvalidDir::new(error, source_path);

                return Ok(SiteSubdir::Invalid(Arc::new(invalid_dir)));
            }

            if fair_dir.audio_files.len() == 1 {
                let track = Track::read_track_dir(
                    cache,
                    context,
                    site_defaults.track,
                    fair_dir,
                    processing
                )?;

                return Ok(SiteSubdir::Track(track));
            } else {
                let multitrack = Multitrack::read_dir(
                    cache,
                    context,
                    fair_dir,
                    processing,
                    site_defaults
                )?;

                return Ok(SiteSubdir::Multitrack(multitrack));
            }
        }

        let site_group = SiteGroup::read_dir(
            cache,
            context,
            fair_dir,
            processing,
            site_defaults
        )?;

        Ok(SiteSubdir::Group(site_group))
    }

    pub fn source_path(&self) -> &SourcePath {
        match self {
            SiteSubdir::Artist(artist) => &artist.source_path,
            SiteSubdir::Catalog(catalog) => &catalog.source_path,
            SiteSubdir::Group(group) => &group.source_path,
            SiteSubdir::Invalid(invalid_dir) => &invalid_dir.source_path,
            SiteSubdir::Multitrack(multitrack) => &multitrack.source_path,
            SiteSubdir::Track(track) => &track.source_path,
        }
    }

    /// Returns None if the source dir points to somewhere else entirely,
    /// otherwise Some(result) where the result indicates success of the
    /// update
    pub fn update_artist(
        &mut self,
        mutation: &mut impl FnMut(&mut Artist) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Option<Result<Arc<Artist>, UpdateError>> {
        match self {
            SiteSubdir::Artist(artist) => {
                if artist.source_path == *source_path {
                    let mut artist_mut = (**artist).clone();

                    let result = mutation(&mut artist_mut)
                        .map(|()| {
                            *artist = Arc::new(artist_mut);
                            Arc::clone(&artist)
                        });

                    return Some(result);
                } else if source_path.starts_with(&artist.source_path) {
                    // An artist can not be nested in an artist, therefore this is
                    // a dead end
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Catalog(catalog) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&catalog.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Group(site_group) => {
                if site_group.source_path == *source_path {
                    return Some(Err(UpdateError::NotFound));
                } else if source_path.starts_with(&site_group.source_path) {
                    let mut site_group_mut = (**site_group).clone();

                    for site_subdir in site_group_mut.dirs.iter_mut() {
                        if let Some(update) = site_subdir.update_artist(mutation, source_path) {
                            if update.is_ok() {
                                *site_group = Arc::new(site_group_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Invalid(invalid_dir) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&invalid_dir.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Multitrack(multitrack) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&multitrack.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Track(track) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&track.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
        }

        None
    }

    /// Returns None if the source dir points to somewhere else entirely,
    /// otherwise Some(result) where the result indicates success of the
    /// update
    pub fn update_catalog(
        &mut self,
        mutation: &mut impl FnMut(&mut Catalog) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Option<Result<Arc<Catalog>, UpdateError>> {
        match self {
            SiteSubdir::Artist(artist) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&artist.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Catalog(catalog) => {
                if catalog.source_path == *source_path {
                    let mut catalog_mut = (**catalog).clone();

                    let result = mutation(&mut catalog_mut)
                        .map(|()| {
                            *catalog = Arc::new(catalog_mut);
                            Arc::clone(&catalog)
                        });

                    return Some(result);
                } else if source_path.starts_with(&catalog.source_path) {
                    // An catalog can not be nested in an catalog, therefore this is
                    // a dead end
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Group(site_group) => {
                if site_group.source_path == *source_path {
                    return Some(Err(UpdateError::NotFound));
                } else if source_path.starts_with(&site_group.source_path) {
                    let mut site_group_mut = (**site_group).clone();

                    for site_subdir in site_group_mut.dirs.iter_mut() {
                        if let Some(update) = site_subdir.update_catalog(mutation, source_path) {
                            if update.is_ok() {
                                *site_group = Arc::new(site_group_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Invalid(invalid_dir) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&invalid_dir.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Multitrack(multitrack) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&multitrack.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Track(track) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&track.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
        }

        None
    }

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>,
        source_path: &SourcePath
    ) -> Result<(), ffs::Error> {
        match self {
            SiteSubdir::Artist(artist) => {
                let mut artist_mut = (**artist).clone();

                artist_mut.update_descendant_from_filesystem(
                    context,
                    processing,
                    source_path
                )?;

                *artist = Arc::new(artist_mut);
            }
            SiteSubdir::Catalog(catalog) => {
                let mut catalog_mut = (**catalog).clone();

                catalog_mut.update_descendant_from_filesystem(
                    context,
                    processing,
                    source_path
                )?;

                *catalog = Arc::new(catalog_mut);
            }
            SiteSubdir::Group(group) => {
                let mut group_mut = (**group).clone();

                group_mut.update_descendant_from_filesystem(
                    cache,
                    context,
                    processing,
                    source_path
                )?;

                *group = Arc::new(group_mut);
            }
            SiteSubdir::Invalid(_) => {
                // We don't track descendants of an invalid dir, so there
                // is nothing to do here
            }
            SiteSubdir::Multitrack(multitrack) => {
                let mut multitrack_mut = (**multitrack).clone();

                multitrack_mut.update_descendant_from_filesystem(
                    cache,
                    context,
                    processing,
                    source_path
                )?;

                *multitrack = Arc::new(multitrack_mut);
            }
            SiteSubdir::Track(track) => {
                let mut track_mut = (**track).clone();

                track_mut.update_descendant_from_filesystem(
                    context,
                    processing,
                    source_path
                )?;

                *track = Arc::new(track_mut);
            }
        }

        Ok(())
    }

    /// Returns None if the source dir points to somewhere else entirely,
    /// otherwise Some(result) where the result indicates success of the
    /// update
    pub fn update_multitrack(
        &mut self,
        mutation: &mut impl FnMut(&mut Multitrack) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Option<Result<Arc<Multitrack>, UpdateError>> {
        match self {
            SiteSubdir::Artist(artist) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&artist.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Catalog(catalog) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&catalog.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Group(site_group) => {
                if site_group.source_path == *source_path {
                    return Some(Err(UpdateError::NotFound));
                } else if source_path.starts_with(&site_group.source_path) {
                    let mut site_group_mut = (**site_group).clone();

                    for site_subdir in site_group_mut.dirs.iter_mut() {
                        if let Some(update) = site_subdir.update_multitrack(mutation, source_path) {
                            if update.is_ok() {
                                *site_group = Arc::new(site_group_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Invalid(invalid_dir) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&invalid_dir.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Multitrack(multitrack) => {
                if multitrack.source_path == *source_path {
                    let mut multitrack_mut = (**multitrack).clone();

                    let result = mutation(&mut multitrack_mut)
                        .map(|()| {
                            multitrack_mut.propagate_default_chains(None);
                            *multitrack = Arc::new(multitrack_mut);
                            Arc::clone(&multitrack)
                        });

                    return Some(result);
                } else if source_path.starts_with(&multitrack.source_path) {
                    // An multitrack can not be nested in an multitrack, therefore this is
                    // a dead end
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Track(track) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&track.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
        }

        None
    }

    /// Returns None if the source dir points to somewhere else entirely,
    /// otherwise Some(result) where the result indicates success of the
    /// update
    pub fn update_site_group(
        &mut self,
        mutation: &mut impl FnMut(&mut SiteGroup) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Option<Result<Arc<SiteGroup>, UpdateError>> {
        match self {
            SiteSubdir::Artist(artist) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&artist.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Catalog(catalog) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&catalog.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Group(site_group) => {
                if site_group.source_path == *source_path {
                    let mut site_group_mut = (**site_group).clone();

                    let result = mutation(&mut site_group_mut)
                        .map(|()| {
                            site_group_mut.propagate_default_chains(None);
                            *site_group = Arc::new(site_group_mut);
                            Arc::clone(&site_group)
                        });

                    return Some(result);                    
                } else if source_path.starts_with(&site_group.source_path) {
                    let mut site_group_mut = (**site_group).clone();

                    for site_subdir in site_group_mut.dirs.iter_mut() {
                        if let Some(update) = site_subdir.update_site_group(mutation, source_path) {
                            if update.is_ok() {
                                *site_group = Arc::new(site_group_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Invalid(invalid_dir) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&invalid_dir.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Multitrack(multitrack) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&multitrack.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Track(track) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&track.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
        }

        None
    }

    /// Returns None if the source dir points to somewhere else entirely,
    /// otherwise Some(result) where the result indicates success of the
    /// update
    pub fn update_track(
        &mut self,
        context: &Context,
        mutation: &mut impl FnMut(&mut Track) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Option<Result<Arc<Track>, UpdateError>> {
        match self {
            SiteSubdir::Artist(artist) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&artist.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Catalog(catalog) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&catalog.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Group(site_group) => {
                if site_group.source_path == *source_path {
                    return Some(Err(UpdateError::NotFound));
                } else if source_path.starts_with(&site_group.source_path) {
                    let mut site_group_mut = (**site_group).clone();

                    for site_subdir in site_group_mut.dirs.iter_mut() {
                        if let Some(update) = site_subdir.update_track(
                            context,
                            mutation,
                            source_path
                        ) {
                            if update.is_ok() {
                                *site_group = Arc::new(site_group_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Invalid(invalid_dir) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&invalid_dir.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Multitrack(multitrack) => {
                if multitrack.source_path == *source_path {
                    return Some(Err(UpdateError::NotFound));
                } else if source_path.starts_with(&multitrack.source_path) {
                    let mut multitrack_mut = (**multitrack).clone();

                    if let Some(track_index) = multitrack_mut.dirless_tracks
                        .iter()
                        .position(|track| track.source_path == *source_path)
                    {
                        // If there are exactly two dir-less tracks in the multitrack and
                        // we (consecutively, below) upgrade one of them to a dir-contained track,
                        // the multitrack ends up directly containing only a single audio file. Per
                        // Faircamp's site directory specification that would implicitly turn the
                        // multitrack directory in a track directory – unless there is an explicit
                        // multitrack.eno manifest present. For this reason we must ensure there is
                        // a multitrack.eno manifest present before we perform the upgrade to a
                        // dir-contained track.
                        if multitrack_mut.dirless_tracks.len() == 2 {
                            let multitrack_manifest_path = multitrack_mut.manifest_path(context);

                            if !multitrack_manifest_path.exists() {
                                // TODO: Register watcher bypass for about to be created multitrack
                                // manifest. To do this we'd need access to the gui_context. This
                                // might require some major architectural work as faircamp_core is
                                // not and should not be aware of the watcher. The answer is
                                // probably that watcher must move into core (?).

                                if let Err(err) = ffs::write(multitrack_manifest_path, "") {
                                    return Some(Err(err.into()));
                                }
                            }
                        }

                        let track_upgrading = multitrack_mut.dirless_tracks.swap_remove(track_index);

                        let mut track_upgrading_mut = (*track_upgrading).clone();

                        let audio_filename = source_path.filename_unchecked();

                        let old_audio_file_path = context.site_dir
                            .join(track_upgrading_mut.source_path.filesystem_relative());

                        let mut new_track_dir_name = Path::new(&audio_filename)
                            .file_stem()
                            .unwrap()
                            .to_string_lossy()
                            .to_string();

                        let mut new_track_dir_path = context.site_dir
                            .join(multitrack.source_path.filesystem_relative())
                            .join(&new_track_dir_name);

                        while new_track_dir_path.exists() {
                            new_track_dir_name = deduplicate_filestem(&new_track_dir_name);
                            new_track_dir_path = context.site_dir
                                .join(multitrack.source_path.filesystem_relative())
                                .join(&new_track_dir_name);
                        }

                        // TODO: Watcher bypass for new dir? But careful: If we fully
                        // bypass all watcher events here, we become responsible to ensure a 100%
                        // correctly updated state after these updates. This must be done with lots
                        // of testing and care (and ideally way before a release).

                        if let Err(err) = ffs::create_dir(new_track_dir_path) {
                            return Some(Err(err.into()));
                        }

                        let new_file_path = context.site_dir
                            .join(multitrack.source_path.filesystem_relative())
                            .join(&new_track_dir_name)
                            .join(&audio_filename);

                        // TODO: Watcher bypass for old and new path? But careful: If we fully
                        // bypass all watcher events here, we become responsible to ensure a 100%
                        // correctly updated state after these updates. This must be done with lots
                        // of testing and care (and ideally way before a release).

                        if let Err(err) = ffs::rename(old_audio_file_path, new_file_path) {
                            return Some(Err(err.into()));
                        }

                        // TODO: In case renaming changes file_meta.modified (not sure if that
                        // is the case on any OS implementation) we would need to update
                        // file_meta.modified in the audio view

                        track_upgrading_mut.audio_view.as_mut().unwrap().file_meta.path =
                            Path::new(&multitrack.source_path.filesystem_relative())
                                .join(&new_track_dir_name)
                                .join(&audio_filename);

                        // TODO: Is there a need to inform the cache of the
                        // moved location? (audio.mutable.views (behind a
                        // Mutex) stores this but we're not touching that
                        // so far)

                        track_upgrading_mut.source_path = multitrack.source_path.join_dir(&new_track_dir_name);

                        let result = mutation(&mut track_upgrading_mut)
                            .map(|()| Arc::new(track_upgrading_mut));

                        return Some(result);
                    }

                    for multitrack_subdir in multitrack_mut.dirs.iter_mut() {
                        if let Some(update) = multitrack_subdir.update_track(mutation, source_path) {
                            if update.is_ok() {
                                *multitrack = Arc::new(multitrack_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Track(track) => {
                if track.source_path == *source_path {
                    let mut track_mut = (**track).clone();

                    let result = mutation(&mut track_mut)
                        .map(|()| {
                            *track = Arc::new(track_mut);
                            Arc::clone(&track)
                        });

                    return Some(result);
                } else if source_path.starts_with(&track.source_path) {
                    // A track can not be nested in a track, therefore this is
                    // a dead end
                    return Some(Err(UpdateError::NotFound));
                }
            }
        }

        None
    }

    /// Returns None if the source dir points to somewhere else entirely,
    /// otherwise Some(result) where the result indicates success of the
    /// update
    pub fn update_track_group(
        &mut self,
        mutation: &mut impl FnMut(&mut TrackGroup) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Option<Result<Arc<TrackGroup>, UpdateError>> {
        match self {
            SiteSubdir::Artist(artist) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&artist.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Catalog(catalog) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&catalog.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Group(site_group) => {
                if site_group.source_path == *source_path {
                    return Some(Err(UpdateError::NotFound));
                } else if source_path.starts_with(&site_group.source_path) {
                    let mut site_group_mut = (**site_group).clone();

                    for site_subdir in site_group_mut.dirs.iter_mut() {
                        if let Some(update) = site_subdir.update_track_group(mutation, source_path) {
                            if update.is_ok() {
                                *site_group = Arc::new(site_group_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Invalid(invalid_dir) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&invalid_dir.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Multitrack(multitrack) => {
                if multitrack.source_path == *source_path {
                    return Some(Err(UpdateError::NotFound));
                } else if source_path.starts_with(&multitrack.source_path) {
                    let mut multitrack_mut = (**multitrack).clone();

                    for multitrack_subdir in multitrack_mut.dirs.iter_mut() {
                        if let Some(update) = multitrack_subdir.update_track_group(mutation, source_path) {
                            if update.is_ok() {
                                *multitrack = Arc::new(multitrack_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            SiteSubdir::Track(track) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&track.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
        }

        None
    }
}
