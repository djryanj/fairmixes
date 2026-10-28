// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use indoc::indoc;
use sanitize_filename::sanitize;

use faircamp_util::ffs;
use faircamp_util::{
    deduplicate_filestem,
    dir_a_to_b_traversal
};

mod read_v1_artist_manifest;
mod read_v1_catalog_manifest;
mod read_v1_release_manifest;
mod read_v1_root_artist_manifest;
mod read_v1_track_manifest;
mod v2_file;
mod v2_manifest;
mod v2_site_manifest;

use v2_file::V2File;
use v2_manifest::V2Manifest;
use v2_site_manifest::V2SiteManifest;


#[derive(Debug)]
struct Ascent {
    pub used_file_names: HashSet<String>,
    pub v2_defaults_dir_path: PathBuf
}

#[derive(Debug)]
struct Migration {
    events: Vec<MigrationEvent>,
    v1_site_dir: PathBuf,
    v2_files: Vec<V2File>,
    v2_manifests: Vec<V2Manifest>,
    v2_site_dir: PathBuf,
    v2_site_manifest: V2SiteManifest
}

#[derive(Debug)]
struct MigrationEvent {
    locations: Vec<String>,
    message: String
}

#[derive(Debug)]
enum Nesting {
    Compatible,
    IncompatibleDeepDescendant,
    IncompatibleDirectDescendant
}

/// Recursively iterates all subdirectories of the passed directory. If a
/// direct descendant directory contains an artist or release manifest,
/// returns Nesting::IncompatibleDirectDescendant, if a deeper directory
/// does, returns Nesting::IncompatibleDeepDescendant. If none of the
/// descendant directories contains an artist or release manifest, returns
/// Nesting::Compatible.
fn analyze_nesting(v1_dir_path: &Path) -> Result<Nesting, ffs::Error> {
    fn detect_incompatible_nesting(
        depth: u8,
        v1_dir_path: &Path
    ) -> Result<Option<u8>, ffs::Error> {
        let mut audio_files_present = false;
        let mut artist_manifest_present = false;
        let mut release_manifest_present = false;
        let mut track_manifest_present = false;

        let mut shallowest_incompatible_nesting = None;

        for dir_entry in ffs::read_dir(v1_dir_path)? {
            let file_type = ffs::file_type(&dir_entry)?;

            if file_type.is_dir() {
                let v1_subdir_path = dir_entry.path();

                if let Some(deeper_depth) = detect_incompatible_nesting(depth + 1, &v1_subdir_path)? {
                    if shallowest_incompatible_nesting.is_none() ||
                        shallowest_incompatible_nesting.is_some_and(|shallowest_depth| deeper_depth < shallowest_depth)
                    {
                        shallowest_incompatible_nesting = Some(deeper_depth);
                    }
                }
            } else if file_type.is_file() {
                let file_name = dir_entry.file_name();

                if file_name == "artist.eno" {
                    artist_manifest_present = true;
                } else if file_name == "release.eno" {
                    release_manifest_present = true;
                } else if file_name == "track.eno" {
                    track_manifest_present = true;
                } else if Path::new(&file_name)
                        .extension()
                        .is_some_and(|extension| {
                            extension.eq_ignore_ascii_case("aif") ||
                            extension.eq_ignore_ascii_case("aifc") ||
                            extension.eq_ignore_ascii_case("aiff") ||
                            extension.eq_ignore_ascii_case("alac") ||
                            extension.eq_ignore_ascii_case("flac") ||
                            extension.eq_ignore_ascii_case("mp3") ||
                            extension.eq_ignore_ascii_case("ogg") ||
                            extension.eq_ignore_ascii_case("opus") ||
                            extension.eq_ignore_ascii_case("wav")
                        })
                {
                    audio_files_present = true;
                }
            }
        }

        if artist_manifest_present || release_manifest_present ||
            (audio_files_present && !track_manifest_present)
        {
            shallowest_incompatible_nesting = Some(depth);
        }

        Ok(shallowest_incompatible_nesting)
    }

    let detection_depth = detect_incompatible_nesting(1, v1_dir_path)?;

    let nesting = match detection_depth {
        Some(1) => Nesting::IncompatibleDirectDescendant,
        Some(_) => Nesting::IncompatibleDeepDescendant,
        None => Nesting::Compatible
    };

    Ok(nesting)
}

fn assign_dir_name(
    proposed_name: &str,
    used_names: &mut HashSet<String>
) -> String {
    let mut candidate_name = sanitize(proposed_name);

    loop {
        if used_names.contains(&candidate_name) {
            candidate_name = deduplicate_filestem(&candidate_name);
        }

        break;
    }

    used_names.insert(candidate_name.clone());

    candidate_name
}

/// Performs the migration, returns a text report
pub fn migrate(
    v1_site_dir: impl Into<PathBuf>,
    v2_site_dir: impl Into<PathBuf>
) -> Result<String, ffs::Error> {
    let mut migration = Migration::new(v1_site_dir, v2_site_dir);

    let message = indoc!(r#"
        [HEADS UP] Clean urls are now opt-in

        Internal page links now by default use the offline-viewable,
        longterm-archiving-friendly "my-album/index.html" form rather
        than "my-album/". If you previously used the --no-clean-urls flag for
        your builds, you can stop doing so – it's now the default. If you
        want to opt (back) in to clean urls, enable the "clean_urls" setting
        in your global site settings/manifest.

        - Documentation (in-depth): https://faircamp.org/docs/2.0.0/reference/site/index.html#site.clean_urls
        - Changelog entry (shorter): https://faircamp.org/changes/2.0.0/#clean-urls-are-now-opt-in
    "#);

    migration.event(message);

    migration.read_v1_catalog_dir()?;
    migration.write_v2_site_dir()?;

    let report = if migration.events.is_empty() {
        String::from("No notable events occured during migration")
    } else {
        migration.events
            .iter()
            .map(|event| {
                let message = &event.message;

                if event.locations.is_empty() {
                    message.to_string()
                } else {
                    let locations = event.locations
                        .iter()
                        .map(|location| format!("- {location}"))
                        .collect::<Vec<_>>()
                        .join("\n");

                    format!("{message}\nOrigin(s) of this notice:\n{locations}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n------\n\n")
    };

    Ok(report)
}

/// Replaces directives of the form {{v1_path:relative/site/path/to/asset.ext}}
/// by looking up the original and final location of the referenced file in v2_files,
/// then determining the relative path from the given v2_manifest_dir_path to the final
/// location of the referenced file.
fn resolve_file_references(
    v2_files: &Vec<V2File>,
    v2_manifest_dir_path: &Path,
    value: &mut String
) {
    if let Some((leading, remainder)) = value.split_once("{{v1_path:") {
        if let Some((v1_canonical_path, trailing)) = remainder.split_once("}}") {
            if let Some(v2_file) = v2_files
                .iter()
                .find(|v2_file| v2_file.v1_canonical_path == Path::new(v1_canonical_path))
            {

                let v2_file_dir_path = v2_file.v2_site_path.parent().unwrap();

                let traversal = dir_a_to_b_traversal(v2_manifest_dir_path, v2_file_dir_path);

                let resolved = traversal.join(v2_file.v2_site_path.file_name().unwrap());
                let resolved_display = resolved.display();

                *value = format!("{leading}{resolved_display}{trailing}")
            }
        }
    }
}

impl Ascent {
    pub fn new(
        descendant_dir_name: impl Into<String>,
        v2_defaults_dir_path: impl Into<PathBuf>
    ) -> Ascent {
        let mut used_file_names = HashSet::new();
        let v2_defaults_dir_path = v2_defaults_dir_path.into();

        used_file_names.insert(descendant_dir_name.into());

        // We blanket reserve the default manifest name, regardless of it
        // being used/written
        used_file_names.insert(String::from("defaults.eno"));

        Ascent {
            used_file_names,
            v2_defaults_dir_path
        }
    }
}

impl Migration {
    /// All file references (practically speaking: theme background images,
    /// release/track covers, artist/catalog images) we encounter are
    /// temporarily encoded as an intermediate reference of the form
    /// {{v1_path:/absolute/path/to}} in our manifest data. These references
    /// are decoded and replaced with the actual paths right before we write
    /// the output of the migration – at this point we know where each file
    /// has been moved to and we can therefore insert the correct file location.
    pub fn encode_file_reference(
        &mut self,
        v1_manifest_file_path: &Path,
        relative_path: &str
    ) -> Option<String> {
        let v1_manifest_dir_path = v1_manifest_file_path.parent().unwrap();

        match dunce::canonicalize(v1_manifest_dir_path.join(relative_path)) {
            Ok(v1_canonical_file_path) => {
                let v1_canonical_file_path_display = v1_canonical_file_path.display();
                let encoded_reference = format!("{{{{v1_path:{v1_canonical_file_path_display}}}}}");

                return Some(encoded_reference);
            }
            Err(err) => {
                let v1_manifest_dir_path_display = v1_manifest_dir_path.display();
                let location = v1_manifest_dir_path_display.to_string();
                let message = format!("[ERROR] File reference {relative_path} not found in {v1_manifest_dir_path_display} ({err})");

                self.event_with_location(location, message);
            }
        }

        None
    }

    pub fn event(
        &mut self,
        message: impl AsRef<str> + Into<String>
    ) {
        if !self.events.iter().any(|event| *&event.message == message.as_ref()) {
            let event = MigrationEvent::new(None, message.into());
            self.events.push(event);
        }
    }

    pub fn event_with_location(
        &mut self,
        location: String,
        message: impl AsRef<str> + Into<String>
    ) {
        if let Some(identical_message) = self.events
            .iter_mut()
            .find(|event| *&event.message == message.as_ref())
        {
            identical_message.locations.push(location);
        } else {
            let event = MigrationEvent::new(Some(location), message.into());
            self.events.push(event);
        }
    }

    pub fn new(
        v1_site_dir: impl Into<PathBuf>,
        v2_site_dir: impl Into<PathBuf>
    ) -> Migration {
        let v1_site_dir = v1_site_dir.into();
        let v2_site_dir = v2_site_dir.into();

        Migration {
            events: Vec::new(),
            v1_site_dir,
            v2_files: Vec::new(),
            v2_manifests: Vec::new(),
            v2_site_manifest: V2SiteManifest::new(),
            v2_site_dir
        }
    }

    pub fn read_v1_catalog_dir(&mut self) -> Result<(), ffs::Error> {
        let mut artist_manifest = None;
        let mut catalog_manifest = None;
        let mut v1_dirs = Vec::new();
        let mut v1_files = Vec::new();

        let mut locally_used_file_names = HashSet::new();

        // We blanket reserve the site manifest file name
        locally_used_file_names.insert(String::from("site.eno"));

        for dir_entry in ffs::read_dir(&self.v1_site_dir)? {
            let file_type = ffs::file_type(&dir_entry)?;

            if file_type.is_dir() {
                let dir_name = dir_entry.file_name().to_string_lossy().to_string();

                if dir_name.starts_with('.') {
                    if dir_name != ".faircamp_build" && dir_name != ".faircamp_cache" {
                        let message = format!("[INFO] Ignoring hidden directory {dir_name}");
                        self.event(message)
                    }
                } else {
                    locally_used_file_names.insert(dir_name);
                    v1_dirs.push(dir_entry);
                }
            } else if file_type.is_file() {
                if dir_entry.file_name() == "artist.eno" {
                    artist_manifest = Some(dir_entry);
                } else if dir_entry.file_name() == "catalog.eno" {
                    catalog_manifest = Some(dir_entry);
                } else {
                    let file_name = dir_entry.file_name();

                    locally_used_file_names.insert(file_name.to_string_lossy().to_string());

                    v1_files.push(dir_entry);
                }
            }
        }

        for dir_entry in v1_dirs {
            let dir_name = dir_entry.file_name();

            let v1_dir_path = dir_entry.path();
            let v2_dir_path = Path::new(&dir_name);

            self.read_v1_dir(
                &mut None,
                &mut locally_used_file_names,
                &v1_dir_path,
                v2_dir_path
            )?;
        }

        for dir_entry in v1_files {
            let file_name = dir_entry.file_name();

            let v1_path = dir_entry.path();
            let v2_site_path = &file_name;

            let v2_file = V2File::new(&v1_path, v2_site_path);

            self.v2_files.push(v2_file);
        }

        if let Some(dir_entry) = catalog_manifest {
            let v1_catalog_manifest_path = dir_entry.path();

            self.read_v1_catalog_manifest(
                &mut locally_used_file_names,
                &v1_catalog_manifest_path
            )?;
        }

        // We process this last because (1) we need v1 root artist settings to
        // override the settings in the v1 catalog manifest, and (2) because
        // we need to compute a new artist directory name that does not
        // collide with any of the existing file/directory names.
        if let Some(dir_entry) = artist_manifest {
            let v1_artist_manifest_path = dir_entry.path();

            self.read_v1_root_artist_manifest(
                &mut locally_used_file_names,
                &v1_artist_manifest_path
            )?;

            let location = v1_artist_manifest_path.display().to_string();
            let message = indoc!("
                [HEADS UP] Your 1.x site directory contains an artist manifest at the root, which is not supported in 2.0 anymore

                The artist manifest was therefore automatically moved to its own subdirectory. If
                you like you can make that artist page the homepage now (this is supported in 2.0),
                merging the separate 'homepage catalog' into the artist page beforehand.

                - Documentation for the homepage setting: https://faircamp.org/docs/2.0.0/reference/artist/index.html#artist.homepage
            ");

            self.event_with_location(location, message);
        }

        Ok(())
    }

    fn read_v1_dir(
        &mut self,
        passed_ascent: &mut Option<Ascent>,
        parent_used_file_names: &mut HashSet<String>,
        v1_dir: &Path,
        v2_site_path: &Path
    ) -> Result<(), ffs::Error> {
        let mut audio_files_present = false;
        let mut artist_manifest = None;
        let mut release_manifest = None;
        let mut track_manifest = None;
        let mut v1_dirs = Vec::new();
        let mut v1_files = Vec::new();

        // These are the filenames used inside the descending, or staying in
        // its virtual place, current directory. It is important that we
        // fully populate this set before we descend into any of the
        // subdirectories (via `read_v1_dir()`) because we need to resolve
        // and deduplicate additional directories against the full and final
        // set of local files and directories (all that don't move).
        let mut locally_used_file_names = HashSet::new();

        for dir_entry in ffs::read_dir(v1_dir)? {
            let file_type = ffs::file_type(&dir_entry)?;

            if file_type.is_dir() {
                let dir_name = dir_entry.file_name().to_string_lossy().to_string();

                if dir_name.starts_with('.') {
                    let message = format!("[INFO] Ignoring hidden directory {dir_name}");
                    self.event(message);
                } else {
                    let v1_dir_path = dir_entry.path();

                    let nesting = analyze_nesting(&v1_dir_path)?;

                    v1_dirs.push((dir_entry, nesting));
                }
            } else if file_type.is_file() {
                let file_name = dir_entry.file_name();

                if file_name == "artist.eno" {
                    artist_manifest = Some(dir_entry);
                    locally_used_file_names.insert(String::from("artist.eno"));
                } else if file_name == "release.eno" {
                    release_manifest = Some(dir_entry);
                    locally_used_file_names.insert(String::from("multitrack.eno"));
                } else if file_name == "track.eno" {
                    track_manifest = Some(dir_entry);
                    locally_used_file_names.insert(String::from("track.eno"));
                } else {
                    v1_files.push(dir_entry);

                    if Path::new(&file_name)
                        .extension()
                        .is_some_and(|extension| {
                            extension.eq_ignore_ascii_case("aif") ||
                            extension.eq_ignore_ascii_case("aifc") ||
                            extension.eq_ignore_ascii_case("aiff") ||
                            extension.eq_ignore_ascii_case("alac") ||
                            extension.eq_ignore_ascii_case("flac") ||
                            extension.eq_ignore_ascii_case("mp3") ||
                            extension.eq_ignore_ascii_case("ogg") ||
                            extension.eq_ignore_ascii_case("opus") ||
                            extension.eq_ignore_ascii_case("wav")
                        })
                    {
                        audio_files_present = true;
                    }

                    locally_used_file_names.insert(file_name.to_string_lossy().to_string());
                }
            }
        }

        for (dir_entry, nesting) in &v1_dirs {
            match nesting {
                Nesting::Compatible |
                Nesting::IncompatibleDeepDescendant => {
                    let dir_name = dir_entry.file_name().to_string_lossy().to_string();

                    locally_used_file_names.insert(dir_name);
                }
                Nesting::IncompatibleDirectDescendant => {
                    // Will be moved out of this directory, therefore not
                    // added to locally_used_file_names
                }
            }
        }

        // First apply a passed ascent (if present)

        let mut v2_adjusted_site_path;

        let implicit_release_dir = audio_files_present && track_manifest.is_none();

        if (artist_manifest.is_some() || release_manifest.is_some() || implicit_release_dir) &&
            let Some(ascent) = passed_ascent
        {
            // Some parent directory contains an artist or release manifest,
            // while this directory also contains an artist or release
            // manifest or implicitly is a release directory because it
            // contains audio files and no track manifest. Therefore we need
            // to ascend (= move) the directory we are currently
            // reading/processing to a directory adjacent to the parent
            // directory.

            let proposed_dir_name = v2_site_path.file_name().unwrap().to_string_lossy();

            let assigned_dir_name = assign_dir_name(
                &proposed_dir_name,
                &mut ascent.used_file_names
            );

            v2_adjusted_site_path = ascent.v2_defaults_dir_path.join(assigned_dir_name);
        } else {
            // The currently processed directory can be transformed in-place
            // (there is no v1 style nesting that is incompatible with v2 and
            // needs to be specifically resolved)

            v2_adjusted_site_path = v2_site_path.to_path_buf();
        }

        // Second apply a descent (if needed)

        // If this directory contains an artist manifest, release manifest or
        // audio files and any nested directory of it does as well (which is
        // not supported in v2), a "descent" is required, in this case:
        // - The current directory is turned into a defaults directory (potentially with a defaults
        //   manifest if there are applicable default settings)
        // - The artist or release manifest inside this directory writes it's default-able settings
        //   to the defaults manifest
        // - All files, manifests and subdirectories "descend" to a subdirectory of the current directory,
        //   which is named the same as the current directory
        // - We recursively pass down "ascent" data to the subdirectories, and each subdirectory
        //   that has an artist or release manifest uses this data to "ascend" to a new
        //   directory inside the current (defaults) directory, adjacent to the directory whose
        //   contents "descended"
        // - A subdirectory that ascends may as well perform a descent at its new location,
        //   again passing down ascent data to its children
        let descent_required =
            (artist_manifest.is_some() || release_manifest.is_some() || implicit_release_dir) &&
            !v1_dirs.iter().all(|(_dir_entry, nesting)| matches!(nesting, Nesting::Compatible));

        let mut local_ascent;
        let v2_defaults_path;

        if descent_required {
            // We descend into a directory that's named the same as the
            // current one. The parent one is basically "Foo [Defaults]"
            // while the one that descends is "Foo [Artist|Release]"
            let descendant_dir_name = v2_adjusted_site_path.file_name().unwrap().to_string_lossy();

            local_ascent = Some(Ascent::new(
                &*descendant_dir_name,
                v2_adjusted_site_path.clone()
            ));

            v2_adjusted_site_path = v2_adjusted_site_path.join(&*descendant_dir_name);
            v2_defaults_path = Some(v2_adjusted_site_path.parent().unwrap().to_path_buf());
        } else {
            local_ascent = None;
            v2_defaults_path = None;
        }

        for dir_entry in v1_files {
            let file_name = dir_entry.file_name();
            let v1_file_path = dir_entry.path();

            let v2_file_path = v2_adjusted_site_path.join(&file_name);

            let v2_file = V2File::new(&v1_file_path, &v2_file_path);

            self.v2_files.push(v2_file);
        }

        for (dir_entry, _nesting) in v1_dirs {
            let dir_name = dir_entry.file_name();
            let v1_dir_path = dir_entry.path();

            let v2_dir_path = v2_adjusted_site_path.join(&dir_name);

            let passed_ascent = match local_ascent.is_some() {
                true => &mut local_ascent,
                false => passed_ascent
            };

            self.read_v1_dir(
                passed_ascent,
                &mut locally_used_file_names,
                &v1_dir_path,
                &v2_dir_path
            )?;
        }

        if let Some(dir_entry) = artist_manifest {
            let v1_artist_manifest_path = dir_entry.path();

            self.read_v1_artist_manifest(
                &v1_artist_manifest_path,
                &v2_adjusted_site_path,
                v2_defaults_path.as_deref()
            )?;
        } else if let Some(dir_entry) = release_manifest {
            let v1_release_manifest_path = dir_entry.path();

            self.read_v1_release_manifest(
                parent_used_file_names,
                &v1_release_manifest_path,
                v2_defaults_path.as_deref(),
                &v2_adjusted_site_path,
            )?;
        } else if let Some(dir_entry) = track_manifest {
            let v1_track_manifest_path = dir_entry.path();

            self.read_v1_track_manifest(
                &v1_track_manifest_path,
                &v2_adjusted_site_path
            )?;
        }

        Ok(())
    }

    pub fn write_v2_site_dir(&mut self) -> Result<(), ffs::Error> {
        ffs::create_dir(&self.v2_site_dir)?;

        // Write v2 files

        for file in &self.v2_files {
            let v2_path = self.v2_site_dir.join(&file.v2_site_path);

            let dir_path = v2_path.parent().unwrap();
            ffs::create_dir_all(&dir_path)?;

            ffs::copy(
                &file.v1_canonical_path,
                &v2_path
            )?;
        }

        // Write v2 site manifest

        self.v2_site_manifest.resolve_file_references(&self.v2_files);

        if !self.v2_site_manifest.is_empty() {
            let site_manifest = self.v2_site_dir.join("site.eno");
            let content = self.v2_site_manifest.render();
            ffs::write(site_manifest, content)?;
        }

        // Render v2 manifests

        for v2_manifest in &mut self.v2_manifests {
            v2_manifest.resolve_file_references(&self.v2_files);

            let content = v2_manifest.render();
            let manifest_path = self.v2_site_dir.join(&v2_manifest.v2_site_path);

            let dir_path = manifest_path.parent().unwrap();
            ffs::create_dir_all(&dir_path)?;

            ffs::write(manifest_path, content)?;
        }

        Ok(())
    }
}

impl MigrationEvent {
    pub fn new(
        location: Option<String>,
        message: String
    ) -> MigrationEvent {
        let mut locations = Vec::new();

        if let Some(location) = location {
            locations.push(location)
        }

        MigrationEvent {
            locations,
            message
        }
    }
}
