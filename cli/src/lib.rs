// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-FileCopyrightText: 2025 Sandro Santilli
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::env;
use std::path::PathBuf;
use std::sync::Mutex;

use anstream::{eprintln, println};
use chrono::{DateTime, Utc};
use clap::ArgMatches;
use indoc::formatdoc;

use faircamp_core::{
    Cache,
    Context,
    PreprocessingError,
    Processing,
    ProcSite,
    Site
};

use faircamp_renderer::Stats;

mod build;
mod cache;
mod clean;
mod cli_reporter;
mod debug;
mod docs;
mod command;
mod migrate;
mod preview;
mod prompt;
mod style;
mod tree;

use build::{handle_build, perform_build, perform_deploy};
use cache::handle_cache;
use clean::handle_clean;
use cli_reporter::CliReporter;
use debug::handle_debug;
use docs::handle_docs;
use migrate::handle_migrate;
use preview::{handle_preview, perform_preview};
use style::{
    BLUE,
    BRIGHT_BLACK,
    BRIGHT_YELLOW,
    MAGENTA,
    RED,
    YELLOW
};
use tree::handle_tree;

pub use command::Edition;

/// Obtain the file name of the currently running executable
/// (for instance "faircamp" or "faircamp-cli").
fn faircamp_executable() -> String {
    env::current_exe()
        .ok()
        .and_then(|path| {
            path.file_name().map(|os_str| os_str.to_string_lossy().to_string())
        })
        .unwrap_or(String::from("faircamp"))
}

fn get_cache(
    matches: &ArgMatches
) -> Result<(Cache, Context, Processing<CliReporter>), ()> {
    let site_dir = get_site_dir_explicit(matches)?;

    let build_dir = matches.get_one::<PathBuf>("build-dir")
        .as_ref()
        .map(|path| path.to_path_buf())
        .unwrap_or_else(|| site_dir.join(".faircamp_build"));

    let cache_dir = matches.get_one::<PathBuf>("cache-dir")
        .as_ref()
        .map(|path| path.to_path_buf())
        .unwrap_or_else(|| site_dir.join(".faircamp_cache"));

    if !matches.get_flag("run-anyway") && faircamp_migrate::detect_v1(&site_dir) {
        let faircamp_executable = faircamp_executable();

        let site_dir_arg = if matches.contains_id("site-dir") {
            let site_dir_display = site_dir.display();
            format!(" --site-dir {site_dir_display}")
        } else {
            String::new()
        };

        let message = formatdoc!("
            {BRIGHT_YELLOW}It looks like you are processing a Faircamp 1.0 site directory.{BRIGHT_YELLOW:#}

            Faircamp can automatically migrate your site directory to 2.0:

            - Your site will be migrated to a new directory
            - Your original site directory will be left untouched
            - All noteworthy changes will be summarized in a report
            - For best results your site should be error-free before migration

            If you want to migrate, run {faircamp_executable} migrate, for instance:

            {faircamp_executable} migrate{site_dir_arg}

            If you want to process this site as-is (not recommended), re-run your previous command with --run-anyway
        ");

        eprintln!("{message}");

        return Err(());
    }

    let processing = Processing::new(CliReporter);

    let context = Context::new(
        build_dir,
        cache_dir,
        site_dir
    );

    match Cache::retrieve(
        &context,
        &processing
    ) {
        Ok(cache) => Ok((cache, context, processing)),
        Err(err) => {
            let cache_dir = context.cache_dir.display();
            let message = formatdoc!("
                Cache retrieval failed due to an io error ({err}).
                This means that a file or folder inside the cache, or even the cache folder itself, could not be deleted or written to.
                Ensure that the cache directory {cache_dir} is accessible and writeable, then try again.
            ");
            eprintln!("{message}");

            Err(())
        }
    }
}

fn get_site(
    matches: &ArgMatches
) -> Result<(Mutex<Cache>, Context, Processing<CliReporter>, Site), ()> {
    let (cache, context, processing) = get_cache(matches)?;

    let cache = Mutex::new(cache);

    let site = match Site::read(
        &cache,
        &context,
        &processing
    ) {
        Ok(site) => site,
        Err(err) => {
            let site_dir = context.site_dir.display();
            let message = formatdoc!("
                Reading the site failed due to an io error ({err}).
                This means that a file or folder inside the site, or even the site folder itself, could not be read.
                Ensure that the site directory {site_dir} is accessible and readable, then try again.
            ");
            eprintln!("{message}");
            return Err(());
        }
    };

    Ok((cache, context, processing, site))
}

/// Gets the site directory either from the explicit --site-dir argument, or
/// otherwise assumes the current directory to be the site directory to
/// operate on. In the latter case, an additional verification step is run:
/// If either `site.eno`, `.faircamp_build/` or `.faircamp_cache/` is found
/// in the current directory, we assume that the directory really is a site
/// directory, and continue. If neither of the three is found, we ask the
/// user to confirm the implicit use of the current directory as site
/// directory.
fn get_site_dir_explicit(matches: &ArgMatches) -> Result<PathBuf, ()> {
    if let Some(path) = matches.get_one::<PathBuf>("site-dir") {
        match dunce::canonicalize(path) {
            Ok(path) => Ok(path),
            Err(err) => {
                eprintln!("{RED}The specified site directory does not exist, is inaccessible, or is not a directory ({err}){RED:#}");
                return Err(());
            }
        }
    } else {
        match env::current_dir() {
            Ok(path) => {
                // TODO: We could also track confirmed/known directories in a
                // ~/.config/faircamp/known_dirs file ("path1\npath2\npath3\n...")
                // to make sure we only ask confirmation once even for
                // directories that have none of the obvious marker
                // files/dirs inside.
                if !matches.get_flag("non-interactive") &&
                    !path.join("site.eno").exists() &&
                    !path.join(".faircamp_build").exists() &&
                    !path.join(".faircamp_cache").exists()
                {
                    let faircamp_executable = faircamp_executable();
                    let path_display = path.display();

                    eprintln!("It looks like you are executing faircamp in this directory for the first time:");
                    eprintln!("{BRIGHT_BLACK}{path_display}{BRIGHT_BLACK:#}\n");
                    eprintln!("To ensure this is correct please confirm (just this one time).");
                    eprintln!("Tip: If you later decide you want to undo and clean up everything written by faircamp you can simply run \"{faircamp_executable} clean\"\n");
                    eprint!("{BRIGHT_YELLOW}Press Enter to confirm, Escape to cancel.{BRIGHT_YELLOW:#} ");

                    if !prompt::confirm_enter_escape()? {
                        eprintln!("Aborted as requested");
                        return Err(());
                    }
                }

                Ok(path)
            }
            Err(err) => {
                eprintln!("{RED}Current working directory can not be determined or is unaccessible ({err}){RED:#}");
                return Err(());
            }
        }
    }
}

/// Gets the site directory either from the explicit --site-dir argument, or
/// otherwise implicitly assumes the current directory to be the site
/// directory to be operated on, without asking user confirmation.
fn get_site_dir_implicit(matches: &ArgMatches) -> Result<PathBuf, ()> {
    if let Some(path) = matches.get_one::<PathBuf>("site-dir") {
        match dunce::canonicalize(path) {
            Ok(path) => Ok(path),
            Err(err) => {
                eprintln!("{RED}The specified site directory does not exist, is inaccessible, or is not a directory ({err}){RED:#}");
                return Err(());
            }
        }
    } else {
        match env::current_dir() {
            Ok(path) => Ok(path),
            Err(err) => {
                eprintln!("{RED}Current working directory can not be determined or is unaccessible ({err}){RED:#}");
                return Err(());
            }
        }
    }
}

/// Returns Ok(true) if everything succeeded and the command was handled by
/// the command line interface, Ok(false) if all went ok but nothing needed
/// to be handled by the CLI, or Err(()) if anything at all went wrong.
pub fn handle(edition: Edition) -> Result<bool, ()> {
    let faircamp_command = command::build(edition);
    let faircamp_matches = faircamp_command.get_matches();

    if let Some((name, matches)) = faircamp_matches.subcommand() {
        match name {
            "build" => handle_build(matches)?,
            "clean" => handle_clean(matches)?,
            "debug" => handle_debug(matches)?,
            "docs" => handle_docs(matches)?,
            "cache" => handle_cache(matches)?,
            "migrate" => handle_migrate(matches)?,
            "preview" => handle_preview(matches)?,
            "tree" => handle_tree(matches)?,
            _ => unreachable!()
        }

        Ok(true)
    } else {
        let handled_by_cli = if
            faircamp_matches.contains_id("help") ||
            faircamp_matches.contains_id("version")
        {
            true
        } else {
            // The command line edition prints the help if there are no
            // commands or arguments passed
            matches!(edition, Edition::CommandLine)
        };

        Ok(handled_by_cli)
    }
}

pub fn preprocess_site(
    invocation_time: DateTime<Utc>,
    matches: &ArgMatches
) -> Result<(Mutex<Cache>, Context, ProcSite, Processing<CliReporter>, Site), ()> {
    let (cache, context, processing) = get_cache(matches)?;

    if context.ffmpeg.is_none() {
        let message = formatdoc!("
            {RED}ffmpeg could not be found{RED:#}

            This is likely a problem with your installation. If you built
            Faircamp yourself, make sure to install ffmpeg on your system.
            You can also compile faircamp with --features use-bundled-ffmpeg
            and place an ffmpeg executable next to the faircamp executable if
            you prefer not to install ffmpeg system-wide.
        ");

        eprintln!("{message}");

        return Err(());
    }

    cache.mark_all_stale(invocation_time);

    eprintln!("You can safely terminate faircamp at any point (using Ctrl+C) - all progress is continuously saved and new builds always continue where the previous build left off.");

    let cache = Mutex::new(cache);

    let site = match Site::read(
        &cache,
        &context,
        &processing
    ) {
        Ok(site) => site,
        Err(err) => {
            let site_dir = context.site_dir.display();
            let message = formatdoc!("
                Reading the site failed due to an io error ({err}).
                This means that a file or folder inside the site, or even the site folder itself, could not be read.
                Ensure that the site directory {site_dir} is accessible and readable, then try again.
            ");
            eprintln!("{message}");
            return Err(());
        }
    };

    let check = site.check();

    if !check.criticals.is_empty() {
        for error in &check.criticals {
            eprintln!("{error}");
        }

        eprintln!("The build has been aborted because unrecoverable errors were encountered, these must be resolved and cannot be ignored.");
        return Err(());
    }

    if !check.errors.is_empty() {
        for error in &check.errors {
            println!("{RED}error{RED:#}:");

            if let Some(location) = error.location() {
                println!("   {BLUE}-->{BLUE:#} {location}");
            }

            println!("");

            for line in error.text().lines() {
                println!("    {line}");
            }

            println!("");
        }
    }

    if !check.warnings.is_empty() {
        for warning in &check.warnings {
            println!("{YELLOW}warning{YELLOW:#}: {warning}");
        }
    }

    if !check.recommendations.is_empty() {
        for recommendation in &check.recommendations {
            println!("{MAGENTA}recommendation{MAGENTA:#}: {recommendation}");
        }
    }

    // TODO: Re-evaluate sensibility of ignore_errors flag existing, the needs/pros/cons of stopping builds b/c of errors
    if !check.errors.is_empty() && !matches.get_flag("ignore-errors") {
        eprintln!("Build was aborted because errors were encountered while reading the site.");
        eprintln!("You can run faircamp with --ignore-errors if you want to build in spite of errors.");
        return Err(());
    }

    // Preprocess the site, writing all required and requested assets
    // (audio, zip archives, images) to the cache directory, producing
    // the "processed site tree" that references all preprocessed text and
    // assets with absolute paths, ready to be passed on to rendering.
    let proc_site = match faircamp_core::preprocess(
        invocation_time,
        &cache,
        &context,
        &processing,
        &site
    ) {
        Ok(proc_site) => proc_site,
        Err(preprocessing_error) => {
            match preprocessing_error {
                // TODO: In CLI operation the user can currently not (gracefully) cancel the build,
                // we could intercept Ctrl+C and trigger processing.cancel to improve that a bit
                PreprocessingError::Cancelled => (),
                PreprocessingError::DecodingError(error) => {
                    // TODO: We are likely missing context (e.g. which file) in the error message.
                    // Follow up the cascade to see if that's the case and how we can enrich the error
                    // with more context (probably a good occasion to turn DecodingError from a generic
                    // From<String> type origin to a specific DecodingError type at the source already).
                    let message = formatdoc!("
                        Preprocessing failed due to an error that occured while decoding an audio file ({error}).
                        Ensure that the file is readable and properly encoded, then try again.
                    ");

                    eprintln!("{message}");
                }
                PreprocessingError::FilesystemError(error) => {
                    let build_dir = context.build_dir.display();
                    let cache_dir = context.cache_dir.display();
                    let site_dir = context.site_dir.display();

                    let message = formatdoc!("
                        Preprocessing the site failed due to an io error ({error}).
                        This means that a file or folder operation inside the site,  cache or build directory failed.
                        Ensure that all three are accessible and readable/writable, then try again:

                        Build directory: {build_dir}
                        Cache directory: {cache_dir}
                        Catalog directory: {site_dir}
                    ");

                    eprintln!("{message}");
                }
            }

            return Err(());
        }
    };

    Ok((cache, context, proc_site, processing, site))
}

pub fn print_stats(
    invocation_time: DateTime<Utc>,
    stats: Stats,
) {
    let elapsed_time_delta = Utc::now().signed_duration_since(invocation_time);

    let elapsed_time_string = if elapsed_time_delta.num_seconds() == 0 {
        format!("{} milliseconds", elapsed_time_delta.num_milliseconds())
    } else if elapsed_time_delta.num_minutes() == 0 {
        format!("{} seconds", elapsed_time_delta.num_seconds())
    } else {
        format!("{} minutes", elapsed_time_delta.num_minutes())
    };

    println!("{}", &stats.to_string());
    println!("Build finished in {}", elapsed_time_string);
}
