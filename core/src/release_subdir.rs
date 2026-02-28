// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex};

use log::info;

use crate::{
    Cache,
    Context,
    FairDir,
    GetAny,
    InvalidDir,
    Origin,
    Processing,
    Propagation,
    ReleaseGroup,
    Reporter,
    SourceDir,
    Track,
    UpdateError
};
use crate::manifest::read_release_group_manifest;

#[derive(Clone, Debug)]
pub enum ReleaseSubdir {
    Group(Arc<ReleaseGroup>),
    Invalid(InvalidDir),
    Track(Arc<Track>)
}

impl ReleaseSubdir {
    pub fn get_any(&self, source_dir: &SourceDir) -> Option<GetAny> {
        match self {
            // TODO: Implement GetAny::Invalid..
            ReleaseSubdir::Invalid(invalid_dir) => (),
            ReleaseSubdir::Group(release_group) => {
                if release_group.source_dir == *source_dir {
                    return Some(GetAny::MultitrackGroup(Arc::clone(&release_group)));
                } else if source_dir.starts_with(&release_group.source_dir) {
                    return release_group.dirs
                        .iter()
                        .find_map(|release_subdir| release_subdir.get_any(source_dir));
                }
            }
            ReleaseSubdir::Track(track) => {
                if track.source_dir == *source_dir {
                    return Some(GetAny::Track(Arc::clone(&track)));
                }

                // TODO: Also allow opening idle subdirs probably (here and everywhere)
            }
        }

        None
    }

    pub fn read<R: Reporter>(
        cache: &Mutex<Cache>,
        context: &Context,
        path: &Path,
        processing: &Processing<R>,
        propagation: Propagation
    ) -> Result<ReleaseSubdir, io::Error> {
        let fair_dir = FairDir::read(
            context,
            path,
            processing
        )?;

        if fair_dir.multiple_manifests() {
            let source_dir = fair_dir.source_dir(context);
            let path_display = path.display();

            let error = format!("A directory in a faircamp catalog may only ever contain one type of manifest, but the directory '{path_display}' contains more than one. The directory will be ignored until this is resolved.");

            let invalid_dir = InvalidDir::new(error, source_dir);

            return Ok(ReleaseSubdir::Invalid(invalid_dir));
        }

        if fair_dir.audio_files.len() == 1 || fair_dir.track_manifest.is_some() {
            let track = Track::read_track_dir(
                cache,
                context,
                fair_dir,
                processing,
                propagation
            )?;

            Ok(ReleaseSubdir::Track(track))
        } else {
            let source_dir = fair_dir.source_dir(context);

            let mut release_group = ReleaseGroup::new(propagation, source_dir.clone());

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
                let release_subdir = ReleaseSubdir::read(
                    cache,
                    context,
                    dir_path,
                    processing,
                    release_group.propagate(&Origin::ReleaseGroup(source_dir.clone()))
                )?;

                release_group.dirs.push(release_subdir);
            }

            Ok(ReleaseSubdir::Group(Arc::new(release_group)))
        }
    }

    pub fn source_dir(&self) -> &SourceDir {
        match self {
            ReleaseSubdir::Group(group) => &group.source_dir,
            ReleaseSubdir::Invalid(invalid_dir) => &invalid_dir.source_dir,
            ReleaseSubdir::Track(track) => &track.source_dir,
        }
    }

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>,
        source_dir: &SourceDir
    ) {
        match self {
            ReleaseSubdir::Group(group) => {
                let mut group_mut = (**group).clone();

                group_mut.update_descendant_from_filesystem(
                    cache,
                    context,
                    processing,
                    source_dir
                );

                *group = Arc::new(group_mut);
            }
            ReleaseSubdir::Invalid(invalid_dir) => {
                // We don't track descendants of an invalid dir, so there
                // is nothing to do here
            }
            ReleaseSubdir::Track(track) => {
                let mut track_mut = (**track).clone();

                track_mut.update_descendant_from_filesystem(
                    context,
                    processing,
                    source_dir
                );

                *track = Arc::new(track_mut);
            }
        }
    }

    /// Returns None if the source dir points to somewhere else entirely,
    /// otherwise Some(result) where the result indicates success of the
    /// update
    pub fn update_track(
        &mut self,
        mutation: &mut impl FnMut(&mut Track) -> Result<(), UpdateError>,
        source_dir: &SourceDir
    ) -> Option<Result<(), UpdateError>> {
        match self {
            ReleaseSubdir::Group(release_group) => {
                if release_group.source_dir == *source_dir {
                    return Some(Err(UpdateError::NotFound));
                } else if source_dir.starts_with(&release_group.source_dir) {
                    let mut release_group_mut = (**release_group).clone();

                    for release_subdir in release_group_mut.dirs.iter_mut() {
                        if let Some(update) = release_subdir.update_track(mutation, source_dir) {
                            if update.is_ok() {
                                *release_group = Arc::new(release_group_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            ReleaseSubdir::Invalid(invalid_dir) => {
                // This also covers a direct match - both cases are a dead end
                if source_dir.starts_with(&invalid_dir.source_dir) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            ReleaseSubdir::Track(track) => {
                if track.source_dir == *source_dir {
                    if track.manifest_errors.is_empty() {
                        let mut track_mut = (**track).clone();
                        mutation(&mut track_mut);
                        *track = Arc::new(track_mut);

                        return Some(Ok(()));
                    } else {
                        return Some(Err(UpdateError::InvalidManifest));
                    }
                } else if source_dir.starts_with(&track.source_dir) {
                    // A track can not be nested in a track, therefore this is
                    // a dead end
                    return Some(Err(UpdateError::NotFound));
                }
            }
        }

        None
    }
}
