// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::{Arc, Mutex};

use faircamp_util::ffs;

use crate::{
    Cache,
    Context,
    FairDir,
    GetAny,
    InvalidDir,
    Processing,
    Reporter,
    SiteCheck,
    SourcePath,
    Track,
    TrackDefaultChains,
    TrackGroup,
    UpdateError
};

#[derive(Clone, Debug)]
pub enum MultitrackSubdir {
    Group(Arc<TrackGroup>),
    Invalid(Arc<InvalidDir>),
    Track(Arc<Track>)
}

impl MultitrackSubdir {
    /// Collect errors on entities throughout the multitrack subdir
    pub fn check(&self, site_check: &mut SiteCheck) {
        match self {
            MultitrackSubdir::Group(track_group) => track_group.check(site_check),
            MultitrackSubdir::Invalid(invalid_dir) => invalid_dir.check(site_check),
            MultitrackSubdir::Track(track) => track.check(site_check)
        }
    }

    pub fn get_any(&self, source_path: &SourcePath) -> Option<GetAny> {
        match self {
            MultitrackSubdir::Group(track_group) => {
                if track_group.source_path == *source_path {
                    return Some(GetAny::TrackGroup(Arc::clone(&track_group)));
                } else if source_path.starts_with(&track_group.source_path) {
                    return track_group.dirs
                        .iter()
                        .find_map(|multitrack_subdir| {
                            multitrack_subdir.get_any(source_path)
                        });
                }
            }
            MultitrackSubdir::Invalid(invalid_dir) => {
                if invalid_dir.source_path == *source_path {
                    return Some(GetAny::InvalidDir(Arc::clone(&invalid_dir)));
                }
            }
            MultitrackSubdir::Track(track) => {
                if track.source_path == *source_path {
                    return Some(GetAny::Track(Arc::clone(&track)));
                } else if source_path.starts_with(&track.source_path) {
                    return track.dirs
                        .iter()
                        .find_map(|idle_subdir| {
                            idle_subdir.get_any(source_path)
                        });
                }
            }
        }

        None
    }

    pub fn propagate_default_chains(
        &mut self,
        default_chains: &TrackDefaultChains
    ) {
        match self {
            MultitrackSubdir::Group(track_group) => {
                let mut track_group_mut = (**track_group).clone();
                track_group_mut.propagate_default_chains(Some(default_chains));
                *track_group = Arc::new(track_group_mut);
            }
            MultitrackSubdir::Invalid(_) => (),
            MultitrackSubdir::Track(track) => {
                let mut track_mut = (**track).clone();
                track_mut.default_chains = default_chains.clone();
                *track = Arc::new(track_mut);
            }
        }
    }

    pub fn read<R: Reporter>(
        cache: &Mutex<Cache>,
        context: &Context,
        path: &Path,
        processing: &Processing<R>,
        track_defaults: TrackDefaultChains
    ) -> Result<MultitrackSubdir, ffs::Error> {
        let fair_dir = FairDir::read(
            context,
            path,
            processing
        )?;

        let manifests_error = if fair_dir.artist_manifest.is_some() {
            Some(String::from("An artist.eno manifest may not be placed in a subdirectory of a multitrack release. Please move the artist manifest to a directory that is adjacent to the multitrack release directory."))
        } else if fair_dir.catalog_manifest.is_some() {
            Some(String::from("A catalog.eno manifest may not be placed in a subdirectory of a multitrack release. Please move the catalog manifest to a directory that is adjacent to the multitrack release directory."))
        } else if fair_dir.catalog_manifest.is_some() {
            Some(String::from("A multitrack.eno manifest may not be placed in a subdirectory of a multitrack release. If you wanted to specify defaults for multiple tracks, use defaults.eno as the filename."))
        } else if fair_dir.site_manifest.is_some() {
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

            return Ok(MultitrackSubdir::Invalid(Arc::new(invalid_dir)));
        }

        if fair_dir.multiple_manifests() {
            let source_path = fair_dir.source_path(context);
            let path_display = path.display();

            let error = format!("A directory in a faircamp catalog may only ever contain one type of manifest, but the directory '{path_display}' contains more than one. The directory will be ignored until this is resolved.");

            let invalid_dir = InvalidDir::new(error, source_path);

            return Ok(MultitrackSubdir::Invalid(Arc::new(invalid_dir)));
        }

        if fair_dir.track_manifest.is_some() {
            let track = Track::read_track_dir(
                cache,
                context,
                track_defaults,
                fair_dir,
                processing
            )?;

            return Ok(MultitrackSubdir::Track(track));
        }

        if !fair_dir.audio_files.is_empty() {
            if fair_dir.audio_files.len() > 1 {
                let source_path = fair_dir.source_path(context);
                let error = format!("Multiple audio files can only be put directly into a multitrack directory, but this multitrack-subdirectory contains multiple. Either wrap each in its own track directory, or move them upwards into the multitrack directory. The directory will be ignored until this is resolved.");

                let invalid_dir = InvalidDir::new(error, source_path);

                return Ok(MultitrackSubdir::Invalid(Arc::new(invalid_dir)));
            }

            if fair_dir.defaults_manifest.is_some() {
                let source_path = fair_dir.source_path(context);
                let error = format!("A directory containing audio files may not contain a defaults.eno manifest. The directory will be ignored until this is resolved.");

                let invalid_dir = InvalidDir::new(error, source_path);

                return Ok(MultitrackSubdir::Invalid(Arc::new(invalid_dir)));
            }

            let track = Track::read_track_dir(
                cache,
                context,
                track_defaults,
                fair_dir,
                processing
            )?;

            return Ok(MultitrackSubdir::Track(track));
        }

        let track_group = TrackGroup::read_dir(
            cache,
            context,
            track_defaults,
            fair_dir,
            processing
        )?;

        Ok(MultitrackSubdir::Group(track_group))
    }

    pub fn source_path(&self) -> &SourcePath {
        match self {
            MultitrackSubdir::Group(group) => &group.source_path,
            MultitrackSubdir::Invalid(invalid_dir) => &invalid_dir.source_path,
            MultitrackSubdir::Track(track) => &track.source_path,
        }
    }

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>,
        source_path: &SourcePath
    ) -> Result<(), ffs::Error> {
        match self {
            MultitrackSubdir::Group(group) => {
                let mut group_mut = (**group).clone();

                group_mut.update_descendant_from_filesystem(
                    cache,
                    context,
                    processing,
                    source_path
                )?;

                *group = Arc::new(group_mut);
            }
            MultitrackSubdir::Invalid(_) => {
                // We don't track descendants of an invalid dir, so there
                // is nothing to do here
            }
            MultitrackSubdir::Track(track) => {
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
    pub fn update_track(
        &mut self,
        mutation: &mut impl FnMut(&mut Track) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Option<Result<Arc<Track>, UpdateError>> {
        match self {
            MultitrackSubdir::Group(track_group) => {
                if track_group.source_path == *source_path {
                    return Some(Err(UpdateError::NotFound));
                } else if source_path.starts_with(&track_group.source_path) {
                    let mut track_group_mut = (**track_group).clone();

                    for multitrack_subdir in track_group_mut.dirs.iter_mut() {
                        if let Some(update) = multitrack_subdir.update_track(mutation, source_path) {
                            if update.is_ok() {
                                *track_group = Arc::new(track_group_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            MultitrackSubdir::Invalid(invalid_dir) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&invalid_dir.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            MultitrackSubdir::Track(track) => {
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
            MultitrackSubdir::Group(track_group) => {
                if track_group.source_path == *source_path {
                    let mut track_group_mut = (**track_group).clone();

                    let result = mutation(&mut track_group_mut)
                        .map(|()| {
                            track_group_mut.propagate_default_chains(None);
                            *track_group = Arc::new(track_group_mut);
                            Arc::clone(&track_group)
                        });

                    return Some(result);
                } else if source_path.starts_with(&track_group.source_path) {
                    let mut track_group_mut = (**track_group).clone();

                    for track_group_subdir in track_group_mut.dirs.iter_mut() {
                        if let Some(update) = track_group_subdir.update_track_group(mutation, source_path) {
                            if update.is_ok() {
                                *track_group = Arc::new(track_group_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            MultitrackSubdir::Invalid(invalid_dir) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&invalid_dir.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            MultitrackSubdir::Track(track) => {
                // This also covers a direct match - both cases are a dead end
                if source_path.starts_with(&track.source_path) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
        }

        None
    }
}
