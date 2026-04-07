// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Arc;

use faircamp_util::ffs;

use crate::{
    Context,
    FairDir,
    GetAny,
    InvalidDir,
    Processing,
    Reporter,
    SourcePath,
    ValidDir
};

/// Directories that are (also recursively) nested within artist or track
/// directories are modeled as idle directories - they can at best be invalid
/// (e.g. because someone attempts to put a manifest in them), or otherwise
/// just valid but idle.
#[derive(Clone, Debug)]
pub enum IdleSubdir {
    /// An idle directory is invalid when it contains a manifest or audio
    /// files.
    Invalid(Arc<InvalidDir>),
    /// No defaults or anything, just grouping
    Valid(Arc<ValidDir>)
}

impl IdleSubdir {
    pub fn get_any(&self, source_path: &SourcePath) -> Option<GetAny> {
        match self {
            IdleSubdir::Invalid(invalid_dir) => {
                return Some(GetAny::InvalidDir(Arc::clone(&invalid_dir)));
            }
            IdleSubdir::Valid(valid_dir) => {
                if valid_dir.source_path == *source_path {
                    return Some(GetAny::ValidDir(Arc::clone(&valid_dir)));
                } else if source_path.starts_with(&valid_dir.source_path) {
                    return valid_dir.dirs
                        .iter()
                        .find_map(|idle_subdir| idle_subdir.get_any(source_path));
                }
            }
        }

        None
    }

    pub fn read<R: Reporter>(
        context: &Context,
        path: &Path,
        processing: &Processing<R>
    ) -> Result<IdleSubdir, ffs::Error> {
        let fair_dir = FairDir::read(
            context,
            path,
            processing
        )?;

        let source_path = fair_dir.source_path(context);

        if fair_dir.any_manifest() {
            let error = format!("A directory nested inside an artist or track directory may not contain any manifest. Please move the manifest to its own directory, adjacent to its parent directory.");
            let invalid_dir = InvalidDir::new(error, source_path);
            return Ok(IdleSubdir::Invalid(Arc::new(invalid_dir)));
        }

        if !fair_dir.audio_files.is_empty() {
            let error = format!("A directory nested inside an artist or track directory may not contain audio files.");
            let invalid_dir = InvalidDir::new(error, source_path);
            return Ok(IdleSubdir::Invalid(Arc::new(invalid_dir)));
        }

        let mut valid_dir = ValidDir::new(source_path);

        for dir_path in &fair_dir.dirs {
            let idle_subdir = IdleSubdir::read(
                context,
                dir_path,
                processing
            )?;

            valid_dir.dirs.push(idle_subdir);
        }

        Ok(IdleSubdir::Valid(Arc::new(valid_dir)))
    }

    pub fn source_path(&self) -> &SourcePath {
        match self {
            IdleSubdir::Invalid(invalid_dir) => &invalid_dir.source_path,
            IdleSubdir::Valid(valid_dir) => &valid_dir.source_path
        }
    }

    pub fn update_descendant_from_filesystem<R: Reporter>(
        &mut self,
        context: &Context,
        processing: &Processing<R>,
        source_path: &SourcePath
    ) -> Result<(), ffs::Error> {
        match self {
            IdleSubdir::Invalid(_) => {
                // We don't track descendants of an invalid dir, so there
                // is nothing to do here
            }
            IdleSubdir::Valid(valid_dir) => {
                let mut valid_dir_mut = (**valid_dir).clone();

                if source_path.is_direct_descendant_of(&valid_dir_mut.source_path) {
                    // Add/replace a direct descendant of the idle subdir

                    let path = context.site_dir.join(source_path.filesystem_relative());

                    let idle_subdir_new = IdleSubdir::read(
                        context,
                        &path,
                        processing
                    )?;

                    if let Some(idle_subdir) = valid_dir_mut.dirs
                        .iter_mut()
                        .find(|idle_subdir| idle_subdir.source_path() == source_path)
                    {
                        *idle_subdir = idle_subdir_new;
                    } else {
                        valid_dir_mut.dirs.push(idle_subdir_new);
                    }
                } else {
                    // Update a deeper descendant of the idle subdir

                    if let Some(idle_subdir) = valid_dir_mut.dirs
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

                *valid_dir = Arc::new(valid_dir_mut);
            }
        }

        Ok(())
    }
}
