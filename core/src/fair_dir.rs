// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};

use faircamp_util::ffs;

use crate::{
    Context,
    Processing,
    ProcessingMessageCategory,
    Reporter,
    SourcePath
};

pub const SUPPORTED_AUDIO_EXTENSIONS: &[&str] = &[
    "aif",
    "aifc",
    "aiff",
    "alac",
    "flac",
    "mp3",
    "ogg",
    "opus",
    "wav"
];

pub const SUPPORTED_IMAGE_EXTENSIONS: &[&str] = &[
    "gif",
    "jpeg",
    "jpg",
    "png",
    "webp"
];

const UNSUPPORTED_AUDIO_EXTENSIONS: &[&str] = &[
    "aac",
    "m4a"
];

/// Convenience wrapper to generically pre-scan directories for
/// repeating/required patterns used in faircamp's folder hierarchy.
#[derive(Debug)]
pub struct FairDir {
    pub artist_manifest: Option<PathBuf>,
    pub audio_files: Vec<PathBuf>,
    pub catalog_manifest: Option<PathBuf>,
    pub defaults_manifest: Option<PathBuf>,
    pub dirs: Vec<PathBuf>,
    pub errors: Vec<String>,
    pub extra_files: Vec<PathBuf>,
    pub image_files: Vec<PathBuf>,
    pub multitrack_manifest: Option<PathBuf>,
    pub path: PathBuf,
    pub site_manifest: Option<PathBuf>,
    pub track_manifest: Option<PathBuf>
}

impl FairDir {
    pub fn any_manifest(&self) -> bool {
        self.artist_manifest.is_some() ||
        self.catalog_manifest.is_some() ||
        self.defaults_manifest.is_some() ||
        self.multitrack_manifest.is_some() ||
        self.site_manifest.is_some() ||
        self.track_manifest.is_some()
    }

    fn new(path: &Path) -> FairDir {
        FairDir {
            artist_manifest: None,
            audio_files: Vec::new(),
            catalog_manifest: None,
            defaults_manifest: None,
            dirs: Vec::new(),
            errors: Vec::new(),
            extra_files: Vec::new(),
            image_files: Vec::new(),
            multitrack_manifest: None,
            path: path.to_owned(),
            site_manifest: None,
            track_manifest: None
        }
    }

    pub fn multiple_manifests(&self) -> bool {
        let count =
            self.artist_manifest.is_some() as usize +
            self.catalog_manifest.is_some() as usize +
            self.defaults_manifest.is_some() as usize +
            self.multitrack_manifest.is_some() as usize +
            self.site_manifest.is_some() as usize +
            self.track_manifest.is_some() as usize;

        count > 1
    }

    pub fn read<R: Reporter>(
        context: &Context,
        path: &Path,
        processing: &Processing<R>
    ) -> Result<FairDir, ffs::Error> {
        let mut fair_dir = FairDir::new(path);

        'dir_entry_iter: for dir_entry in ffs::read_dir(path)? {
            let filename_os_string = dir_entry.file_name();
            let filename = filename_os_string.to_string_lossy();
            let path = dir_entry.path();

            if filename.starts_with('.') {
                if path != context.build_dir && path != context.cache_dir {
                    let message = format!("Ignoring hidden file '{filename}'");
                    processing.report(ProcessingMessageCategory::Warning, message);
                }

                continue
            }

            let file_type = ffs::file_type(&dir_entry)?;

            if file_type.is_dir() {
                let dir_canonicalized = ffs::canonicalize(&path)?;

                for special_dir in &[&context.build_dir, &context.cache_dir] {
                    if let Ok(special_dir_canonicalized) = special_dir.canonicalize() {
                        if dir_canonicalized == special_dir_canonicalized {
                            let path_display = special_dir.display();
                            let message = format!("Ignoring special directory {path_display}");

                            processing.report(ProcessingMessageCategory::Warning, message);

                            continue 'dir_entry_iter;
                        }
                    }
                }

                for exclude_pattern in &context.exclude_patterns {
                    if let Some(dir_str) = path.to_str() {
                        if dir_str.contains(exclude_pattern) {
                            let path_display = path.display();
                            let message = format!("Ignoring directory {path_display} and all below (excluded by pattern '{exclude_pattern}')");

                            processing.report(ProcessingMessageCategory::Warning, message);

                            continue 'dir_entry_iter;
                        }
                    }
                }

                fair_dir.dirs.push(path);
            } else if file_type.is_file() {
                for exclude_pattern in &context.exclude_patterns {
                    let dir_entry_path = dir_entry.path();
                    let dir_entry_path_string = dir_entry_path.to_string_lossy();

                    if dir_entry_path_string.contains(exclude_pattern) {
                        let path_display = dir_entry_path.display();
                        let message = format!("Ignoring file {path_display} (excluded by pattern '{exclude_pattern}')");

                        processing.report(ProcessingMessageCategory::Warning, message);

                        continue 'dir_entry_iter
                    }
                }

                if !context.include_patterns.is_empty() {
                    let mut include = false;

                    for include_pattern in &context.include_patterns {
                        let dir_entry_path = dir_entry.path();
                        let dir_entry_path_string = dir_entry_path.to_string_lossy();

                        if dir_entry_path_string.contains(include_pattern) {
                            include = true;
                            break
                        }
                    }

                    if !include {
                        let dir_entry_path = dir_entry.path();
                        let path_display = dir_entry_path.display();
                        let message = format!("Ignoring file {path_display} (matches no include pattern)");

                        processing.report(ProcessingMessageCategory::Warning, message);

                        continue 'dir_entry_iter
                    }
                }

                if path.ends_with("artist.eno") {
                    fair_dir.artist_manifest = Some(path);
                } else if path.ends_with("catalog.eno") {
                    fair_dir.catalog_manifest = Some(path);
                } else if path.ends_with("defaults.eno") {
                    fair_dir.defaults_manifest = Some(path);
                } else if path.ends_with("multitrack.eno") {
                    fair_dir.multitrack_manifest = Some(path);
                } else if path.ends_with("site.eno") {
                    fair_dir.site_manifest = Some(path);
                } else if path.ends_with("track.eno") {
                    fair_dir.track_manifest = Some(path);
                } else if let Some(extension) = path.extension() {
                    if extension.eq_ignore_ascii_case("eno") {
                        let path_display = path.display();
                        let error = format!("A manifest named '{filename}' was encountered at '{path_display}', but this name is not recognized (allowed ones are 'artist.eno', 'catalog.eno', 'multitrack.eno', and 'track.eno')");
                        fair_dir.errors.push(error);
                    } else if SUPPORTED_AUDIO_EXTENSIONS
                        .iter()
                        .any(|supported_audio_extension| extension.eq_ignore_ascii_case(supported_audio_extension))
                    {
                        fair_dir.audio_files.push(path);
                    } else if SUPPORTED_IMAGE_EXTENSIONS
                        .iter()
                        .any(|supported_video_extension| extension.eq_ignore_ascii_case(supported_video_extension))
                    {
                        fair_dir.image_files.push(path);
                    } else if UNSUPPORTED_AUDIO_EXTENSIONS
                        .iter()
                        .any(|unsupported_audio_extension| extension.eq_ignore_ascii_case(unsupported_audio_extension))
                    {
                        let extension_display = extension.display();
                        let error = format!("Audio files with the extension '{extension_display}' are not (yet) supported.");
                        fair_dir.errors.push(error);
                    } else {
                        fair_dir.extra_files.push(path);
                    }
                } else {
                    fair_dir.extra_files.push(path);
                }
            } else if file_type.is_symlink() {
                let path_display = path.display();
                let message = format!("Ignoring symlink '{path_display}'");

                processing.report(ProcessingMessageCategory::Warning, message);
            } else {
                let path_display = path.display();
                let message = format!("Ignoring unsupported file '{path_display}'");

                processing.report(ProcessingMessageCategory::Warning, message);
            }
        }

        Ok(fair_dir)
    }

    /// FairDir stores a platform-specific, absolute path internally. With
    /// this method it instead returns the relative [SourcePath] inside the
    /// site directory.
    pub fn source_path(&self, context: &Context) -> SourcePath {
        SourcePath::from_absolute_dir_path(context, &self.path)
    }
}
