// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::{
    Artist,
    Cache,
    CatalogGroup,
    Context,
    FairDir,
    GetAny,
    InvalidDir,
    Processing,
    Propagation,
    Release,
    Reporter,
    SourceDir,
    Track,
    UpdateError
};

/// Represents a directory on the file system inside the catalog directory.
/// This usually coincides with the directory containing either an artist,
/// release or track. Otherwise it's a "folder", a directory just used for
/// organizational purposes.
#[derive(Clone, Debug)]
pub enum CatalogSubdir {
    Artist(Arc<Artist>),
    /// No defaults or anything, just grouping
    Group(Arc<CatalogGroup>),
    /// An invalid state like artist.eno and release.eno manifests in the same
    /// directory, or catalog.eno outside of the root directory
    Invalid(InvalidDir),
    Release(Arc<Release>),
    Track(Arc<Track>)
}

impl CatalogSubdir {
    pub fn get_any(&self, source_dir: &SourceDir) -> Option<GetAny> {
        match self {
            CatalogSubdir::Artist(artist) => {
                if artist.source_dir == *source_dir {
                    return Some(GetAny::Artist(Arc::clone(&artist)));
                }
            }
            // TODO: Implement GetAny::Invalid..
            CatalogSubdir::Invalid(invalid_dir) => (),
            CatalogSubdir::Group(catalog_group) => {
                if catalog_group.source_dir == *source_dir {
                    return Some(GetAny::CatalogGroup(Arc::clone(&catalog_group)));
                } else if source_dir.starts_with(&catalog_group.source_dir) {
                    return catalog_group.dirs
                        .iter()
                        .find_map(|catalog_subdir| catalog_subdir.get_any(source_dir));
                }
            }
            CatalogSubdir::Release(release) => {
                if release.source_dir == *source_dir {
                    return Some(GetAny::Multitrack(Arc::clone(&release)));
                } else if source_dir.starts_with(&release.source_dir) {
                    return release.dirs
                        .iter()
                        .find_map(|release_subdir| release_subdir.get_any(source_dir));
                }
            }
            CatalogSubdir::Track(track) => {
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
    ) -> Result<CatalogSubdir, io::Error> {
        let fair_dir = FairDir::read(
            context,
            path,
            processing
        )?;

        if fair_dir.catalog_manifest.is_some() {
            let catalog_dir_display = context.catalog_dir.display();
            let path_display = path.display();
            let error = format!("A catalog.eno manifest may only be placed at the root of the catalog directory, however it was found in a subdirectory (at '{path_display}'). Please move it to the folder '{catalog_dir_display}'");

            let source_dir = fair_dir.source_dir(context);

            let invalid_dir = InvalidDir::new(error, source_dir);

            return Ok(CatalogSubdir::Invalid(invalid_dir));
        }

        if fair_dir.multiple_manifests() {
            let path_display = path.display();
            let error = format!("A directory in a faircamp catalog may only ever contain an artist.eno, defaults.eno, release.eno or track.eno manifest (one of them), but the directory '{path_display}' contains more than one. The directory will be ignored until this is resolved.");

            let source_dir = fair_dir.source_dir(context);

            let invalid_dir = InvalidDir::new(error, source_dir);

            return Ok(CatalogSubdir::Invalid(invalid_dir));
        }

        if fair_dir.artist_manifest.is_some() {
            let artist = Artist::read_dir(
                cache,
                context,
                fair_dir,
                processing,
                propagation
            )?;

            return Ok(CatalogSubdir::Artist(artist));
        }

        if fair_dir.release_manifest.is_some() {
            let release = Release::read_dir(
                cache,
                context,
                fair_dir,
                processing,
                propagation
            )?;

            return Ok(CatalogSubdir::Release(release));
        }

        if fair_dir.track_manifest.is_some() {
            let track = Track::read_track_dir(
                cache,
                context,
                fair_dir,
                processing,
                propagation
            )?;

            return Ok(CatalogSubdir::Track(track));
        }

        if !fair_dir.audio_files.is_empty() {
            if fair_dir.defaults_manifest.is_some() {
                let source_dir = fair_dir.source_dir(context);
                let error = format!("A directory containing audio files may not contain a defaults.eno manifest. The directory will be ignored until this is resolved.");

                let invalid_dir = InvalidDir::new(error, source_dir);

                return Ok(CatalogSubdir::Invalid(invalid_dir));
            }

            if fair_dir.audio_files.len() == 1 {
                let track = Track::read_track_dir(
                    cache,
                    context,
                    fair_dir,
                    processing,
                    propagation
                )?;

                return Ok(CatalogSubdir::Track(track));
            } else {
                let release = Release::read_dir(
                    cache,
                    context,
                    fair_dir,
                    processing,
                    propagation
                )?;

                return Ok(CatalogSubdir::Release(release));
            }
        }

        let catalog_group = CatalogGroup::read_dir(
            cache,
            context,
            fair_dir,
            processing,
            propagation
        )?;

        Ok(CatalogSubdir::Group(catalog_group))
    }

    pub fn source_dir(&self) -> &SourceDir {
        match self {
            CatalogSubdir::Artist(artist) => &artist.source_dir,
            CatalogSubdir::Group(group) => &group.source_dir,
            CatalogSubdir::Invalid(invalid_dir) => &invalid_dir.source_dir,
            CatalogSubdir::Release(release) => &release.source_dir,
            CatalogSubdir::Track(track) => &track.source_dir,
        }
    }

    /// Returns None if the source dir points to somewhere else entirely,
    /// otherwise Some(result) where the result indicates success of the
    /// update
    pub fn update_artist(
        &mut self,
        mutation: &mut impl FnMut(&mut Artist) -> Result<(), UpdateError>,
        source_dir: &SourceDir
    ) -> Option<Result<(), UpdateError>> {
        match self {
            CatalogSubdir::Artist(artist) => {
                if artist.source_dir == *source_dir {
                    if artist.manifest_errors.is_empty() {
                        let mut artist_mut = (**artist).clone();
                        mutation(&mut artist_mut);
                        *artist = Arc::new(artist_mut);

                        return Some(Ok(()));
                    } else {
                        return Some(Err(UpdateError::InvalidManifest));
                    }
                } else if source_dir.starts_with(&artist.source_dir) {
                    // An artist can not be nested in an artist, therefore this is
                    // a dead end
                    return Some(Err(UpdateError::NotFound));
                }
            }
            CatalogSubdir::Group(catalog_group) => {
                if catalog_group.source_dir == *source_dir {
                    return Some(Err(UpdateError::NotFound));
                } else if source_dir.starts_with(&catalog_group.source_dir) {
                    let mut catalog_group_mut = (**catalog_group).clone();

                    for catalog_subdir in catalog_group_mut.dirs.iter_mut() {
                        if let Some(update) = catalog_subdir.update_artist(mutation, source_dir) {
                            if update.is_ok() {
                                *catalog_group = Arc::new(catalog_group_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            CatalogSubdir::Invalid(invalid_dir) => {
                // This also covers a direct match - both cases are a dead end
                if source_dir.starts_with(&invalid_dir.source_dir) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            CatalogSubdir::Release(release) => {
                // This also covers a direct match - both cases are a dead end
                if source_dir.starts_with(&release.source_dir) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            CatalogSubdir::Track(track) => {
                // This also covers a direct match - both cases are a dead end
                if source_dir.starts_with(&track.source_dir) {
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
        source_dir: &SourceDir
    ) -> Result<(), io::Error> {
        match self {
            CatalogSubdir::Artist(artist) => {
                let mut artist_mut = (**artist).clone();

                artist_mut.update_descendant_from_filesystem(
                    context,
                    processing,
                    source_dir
                )?;

                *artist = Arc::new(artist_mut);
            }
            CatalogSubdir::Group(group) => {
                let mut group_mut = (**group).clone();

                group_mut.update_descendant_from_filesystem(
                    cache,
                    context,
                    processing,
                    source_dir
                )?;

                *group = Arc::new(group_mut);
            }
            CatalogSubdir::Invalid(invalid_dir) => {
                // We don't track descendants of an invalid dir, so there
                // is nothing to do here
            }
            CatalogSubdir::Release(release) => {
                let mut release_mut = (**release).clone();

                release_mut.update_descendant_from_filesystem(
                    cache,
                    context,
                    processing,
                    source_dir
                );

                *release = Arc::new(release_mut);
            }
            CatalogSubdir::Track(track) => {
                let mut track_mut = (**track).clone();

                track_mut.update_descendant_from_filesystem(
                    context,
                    processing,
                    source_dir
                )?;

                *track = Arc::new(track_mut);
            }
        }

        Ok(())
    }

    /// Returns None if the source dir points to somewhere else entirely,
    /// otherwise Some(result) where the result indicates success of the
    /// update
    pub fn update_release(
        &mut self,
        mutation: &mut impl FnMut(&mut Release) -> Result<(), UpdateError>,
        source_dir: &SourceDir
    ) -> Option<Result<(), UpdateError>> {
        match self {
            CatalogSubdir::Artist(artist) => {
                // This also covers a direct match - both cases are a dead end
                if source_dir.starts_with(&artist.source_dir) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            CatalogSubdir::Group(catalog_group) => {
                if catalog_group.source_dir == *source_dir {
                    return Some(Err(UpdateError::NotFound));
                } else if source_dir.starts_with(&catalog_group.source_dir) {
                    let mut catalog_group_mut = (**catalog_group).clone();

                    for catalog_subdir in catalog_group_mut.dirs.iter_mut() {
                        if let Some(update) = catalog_subdir.update_release(mutation, source_dir) {
                            if update.is_ok() {
                                *catalog_group = Arc::new(catalog_group_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            CatalogSubdir::Invalid(invalid_dir) => {
                // This also covers a direct match - both cases are a dead end
                if source_dir.starts_with(&invalid_dir.source_dir) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            CatalogSubdir::Release(release) => {
                if release.source_dir == *source_dir {
                    if release.manifest_errors.is_empty() {
                        let mut release_mut = (**release).clone();
                        mutation(&mut release_mut);
                        *release = Arc::new(release_mut);

                        return Some(Ok(()));
                    } else {
                        return Some(Err(UpdateError::InvalidManifest));
                    }
                } else if source_dir.starts_with(&release.source_dir) {
                    // An release can not be nested in an release, therefore this is
                    // a dead end
                    return Some(Err(UpdateError::NotFound));
                }
            }
            CatalogSubdir::Track(track) => {
                // This also covers a direct match - both cases are a dead end
                if source_dir.starts_with(&track.source_dir) {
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
        mutation: &mut impl FnMut(&mut Track) -> Result<(), UpdateError>,
        source_dir: &SourceDir
    ) -> Option<Result<(), UpdateError>> {
        match self {
            CatalogSubdir::Artist(artist) => {
                // This also covers a direct match - both cases are a dead end
                if source_dir.starts_with(&artist.source_dir) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            CatalogSubdir::Group(catalog_group) => {
                if catalog_group.source_dir == *source_dir {
                    return Some(Err(UpdateError::NotFound));
                } else if source_dir.starts_with(&catalog_group.source_dir) {
                    let mut catalog_group_mut = (**catalog_group).clone();

                    for catalog_subdir in catalog_group_mut.dirs.iter_mut() {
                        if let Some(update) = catalog_subdir.update_track(mutation, source_dir) {
                            if update.is_ok() {
                                *catalog_group = Arc::new(catalog_group_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            CatalogSubdir::Invalid(invalid_dir) => {
                // This also covers a direct match - both cases are a dead end
                if source_dir.starts_with(&invalid_dir.source_dir) {
                    return Some(Err(UpdateError::NotFound));
                }
            }
            CatalogSubdir::Release(release) => {
                if release.source_dir == *source_dir {
                    return Some(Err(UpdateError::NotFound));
                } else if source_dir.starts_with(&release.source_dir) {
                    let mut release_mut = (**release).clone();

                    for release_subdir in release_mut.dirs.iter_mut() {
                        if let Some(update) = release_subdir.update_track(mutation, source_dir) {
                            if update.is_ok() {
                                *release = Arc::new(release_mut);
                            }

                            return Some(update);
                        }
                    }

                    return Some(Err(UpdateError::NotFound));
                }
            }
            CatalogSubdir::Track(track) => {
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
