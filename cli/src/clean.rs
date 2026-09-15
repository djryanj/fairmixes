// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};

use anstream::{eprint, eprintln};
use clap::ArgMatches;

use crate::get_site_dir_implicit;
use crate::prompt;
use crate::style::{
    BRIGHT_BLACK,
    BRIGHT_YELLOW,
    RED
};

pub fn handle_clean(clean_matches: &ArgMatches) -> Result<(), ()> {
    match clean_matches.subcommand() {
        Some(("build", build_matches)) => {
            let build_dir = if let Some(path) = build_matches.get_one::<PathBuf>("build-dir") {
                path.to_path_buf()
            } else {
                get_site_dir_implicit(build_matches)?.join(".faircamp_build")
            };

            let build_dir_display = build_dir.display();

            if build_dir.exists() {
                perform_clean_build(
                    &build_dir,
                    build_dir_display,
                    build_matches
                )?;
            } else {
                eprintln!("{BRIGHT_YELLOW}No build directory exists at {build_dir_display}, nothing to delete.{BRIGHT_YELLOW:#}");
            }
        }
        Some(("cache", cache_matches)) => {
            let cache_dir = if let Some(path) = cache_matches.get_one::<PathBuf>("cache-dir") {
                path.to_path_buf()
            } else {
                get_site_dir_implicit(cache_matches)?.join(".faircamp_cache")
            };

            let cache_dir_display = cache_dir.display();

            if cache_dir.exists() {
                perform_clean_cache(
                    &cache_dir,
                    cache_dir_display,
                    cache_matches
                )?;
            } else {
                eprintln!("{BRIGHT_YELLOW}No cache directory exists at {cache_dir_display}, nothing to delete.{BRIGHT_YELLOW:#}");
            }
        }
        Some(_) => unreachable!(),
        None => {
            let build_dir = if let Some(path) = clean_matches.get_one::<PathBuf>("build-dir") {
                path.to_path_buf()
            } else {
                get_site_dir_implicit(clean_matches)?.join(".faircamp_build")
            };

            let cache_dir = if let Some(path) = clean_matches.get_one::<PathBuf>("cache-dir") {
                path.to_path_buf()
            } else {
                get_site_dir_implicit(clean_matches)?.join(".faircamp_cache")
            };

            let build_dir_display = build_dir.display();
            let cache_dir_display = cache_dir.display();

            let build_dir_exists = build_dir.exists();
            let cache_dir_exists = cache_dir.exists();

            if build_dir_exists {
                if cache_dir_exists {
                    if !clean_matches.get_flag("non-interactive") {
                        eprintln!("This will delete the build and cache directories for this site:");
                        eprintln!("- {build_dir_display}");
                        eprintln!("- {cache_dir_display}");

                        eprint!("{BRIGHT_YELLOW}Really delete these directories? [Y/n]{BRIGHT_YELLOW:#} ");

                        if !prompt::confirm_y_n()? {
                            eprintln!("Aborted as requested");
                            return Err(());
                        }
                    }

                    if let Err(err) = fs::remove_dir_all(&build_dir) {
                        eprintln!("{RED}Removal of build directory failed: {err}{RED:#}");
                        return Err(());
                    }

                    if let Err(err) = fs::remove_dir_all(&cache_dir) {
                        eprintln!("{RED}Removal of cache directory failed: {err}{RED:#}");
                        return Err(());
                    }

                    eprintln!("The build ({build_dir_display}) and cache ({cache_dir_display}) directories were deleted");
                } else {
                    eprintln!("{BRIGHT_YELLOW}No cache directory exists at {cache_dir_display}, skipping its deletion.{BRIGHT_YELLOW:#}");

                    perform_clean_build(
                        &build_dir,
                        build_dir_display,
                        clean_matches
                    )?;
                }
            } else if cache_dir_exists {
                eprintln!("{BRIGHT_YELLOW}No build directory exists at {build_dir_display}, skipping its deletion.{BRIGHT_YELLOW:#}");

                perform_clean_cache(
                    &cache_dir,
                    cache_dir_display,
                    clean_matches
                )?;
            } else {
                eprintln!("{BRIGHT_YELLOW}Neither build (1) nor cache (2) directory exist, nothing to delete.{BRIGHT_YELLOW:#}");
                eprintln!("{BRIGHT_BLACK}[1] {build_dir_display}{BRIGHT_BLACK:#}");
                eprintln!("{BRIGHT_BLACK}[2] {cache_dir_display}{BRIGHT_BLACK:#}");
            }
        }
    }

    Ok(())
}

/// Deletes the build directory, asking for confirmation beforehand if not
/// disabled with --non-interactive. This does not check or care whether the
/// build directory even exists (but won't fail if it doesn't).
fn perform_clean_build(
    build_dir: &Path,
    build_dir_display: impl Display,
    build_matches: &ArgMatches
) -> Result<(), ()> {
    if !build_matches.get_flag("non-interactive") {
        eprintln!("This will delete the build directory for this site:");
        eprintln!("{build_dir_display}");

        eprint!("{BRIGHT_YELLOW}Really delete this directory? [Y/n]{BRIGHT_YELLOW:#} ");

        if !prompt::confirm_y_n()? {
            eprintln!("Aborted as requested");
            return Err(());
        }
    }

    if let Err(err) = fs::remove_dir_all(&build_dir) {
        eprintln!("{RED}Removal of build directory failed: {err}{RED:#}");
        return Err(());
    }

    eprintln!("The build directory {build_dir_display} was deleted");

    Ok(())
}

/// Deletes the cache directory, asking for confirmation beforehand if not
/// disabled with --non-interactive. This does not check or care whether the
/// cache directory even exists (but won't fail if it doesn't).
fn perform_clean_cache(
    cache_dir: &Path,
    cache_dir_display: impl Display,
    cache_matches: &ArgMatches
) -> Result<(), ()> {
    if !cache_matches.get_flag("non-interactive") {
        eprintln!("This will delete the cache directory for this site:");
        eprintln!("{cache_dir_display}");

        eprint!("{BRIGHT_YELLOW}Really delete this directory? [Y/n]{BRIGHT_YELLOW:#} ");

        if !prompt::confirm_y_n()? {
            eprintln!("Aborted as requested");
            return Err(());
        }
    }

    if let Err(err) = fs::remove_dir_all(&cache_dir) {
        eprintln!("{RED}Removal of cache directory failed: {err}{RED:#}");
        return Err(());
    }

    eprintln!("The cache directory {cache_dir_display} was deleted");

    Ok(())
}
