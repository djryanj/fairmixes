// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};

use faircamp_util::ffs;
use faircamp_util::deduplicate_filestem;
use faircamp_version::VERSION_WITHOUT_PATCH;

mod v1_to_v2;

pub struct MigrationResult {
    pub report: PathBuf,
    pub site_dir: PathBuf
}

/// Applies cheap heuristics that check for the presence of certain types of
/// manifests in the site directory to make an educated guess whether this
/// might be a v1 site directory. The heuristics notably discard signs of a
/// v1 site (e.g. a catalog manifest at the site directory root or the
/// presence of release manifests) if there are already signs for a v2 site
/// (such as the v2 site manifest or multitrack manifests being
/// encountered) – this prevents false positives when people accidentally
/// still use v1 manifests in v2 sites due to "muscle memory" (literally and
/// metaphorically speaking).
pub fn detect_v1(site_dir: &Path) -> bool {
    // First, if there is a site manifest (which only exists in v2), we
    // conclude the site is already (meant to be) a v2 site, without running
    // any further checks.

    let v2_site_manifest = site_dir.join("site.eno");

    if v2_site_manifest.exists() {
        return false;
    }

    // Second, if there is no v2 site manifest at the root but we instead find
    // a catalog manifest there, we assume it's a v1 style global catalog
    // manifest and determine this to be a v1 site.

    let v1_catalog_manifest = site_dir.join("catalog.eno");

    if v1_catalog_manifest.exists() {
        return true;
    }

    // Third, if we find at least one v1 release manifest, but not a single v2
    // multitrack manifest, we assume this is a v1 site as well.

    fn recursively_detect_v1_release_manifest(dir: &Path) -> bool {
        if let Ok(dir_entries) = ffs::read_dir(dir) {
            for dir_entry in dir_entries {
                if let Ok(file_type) = dir_entry.file_type() {
                    if file_type.is_dir() {
                        if recursively_detect_v1_release_manifest(&dir_entry.path()) {
                            return true;
                        }
                    } else if file_type.is_file() {
                        if dir_entry.file_name() == "release.eno" {
                            return true;
                        }
                    }
                }
            }
        }

        false
    }

    fn recursively_detect_v2_multitrack_manifest(dir: &Path) -> bool {
        if let Ok(dir_entries) = ffs::read_dir(dir) {
            for dir_entry in dir_entries {
                if let Ok(file_type) = dir_entry.file_type() {
                    if file_type.is_dir() {
                        if recursively_detect_v2_multitrack_manifest(&dir_entry.path()) {
                            return true;
                        }
                    } else if file_type.is_file() {
                        if dir_entry.file_name() == "multitrack.eno" {
                            return true;
                        }
                    }
                }
            }
        }

        false
    }

    recursively_detect_v1_release_manifest(site_dir) &&
    !recursively_detect_v2_multitrack_manifest(site_dir)
}

pub fn migrate_v1_to_v2(v1_site_dir: &Path) -> Result<MigrationResult, ffs::Error> {
    let mut v2_site_dir_name = v1_site_dir
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string();

    v2_site_dir_name.push_str("_v2");

    let mut v2_site_dir = v1_site_dir.with_file_name(&v2_site_dir_name);

    while v2_site_dir.exists() {
        v2_site_dir_name = deduplicate_filestem(&v2_site_dir_name);
        v2_site_dir = v2_site_dir.with_file_name(&v2_site_dir_name);
    }

    let migration_report_file_name = format!("faircamp_{VERSION_WITHOUT_PATCH}_migration_report.html");
    let migration_report_file = v2_site_dir.join(migration_report_file_name);

    let report = v1_to_v2::migrate(v1_site_dir, &v2_site_dir)?;

    ffs::write(&migration_report_file, report)?;

    let migration = MigrationResult {
        report: migration_report_file,
        site_dir: v2_site_dir
    };

    Ok(migration)
}
