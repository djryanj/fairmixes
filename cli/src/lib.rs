// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-FileCopyrightText: 2025 Sandro Santilli
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::env;
use std::fs;
use std::net::IpAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use anstream::{eprintln, println};
use chrono::{DateTime, Utc};
use clap::ArgMatches;
use indoc::formatdoc;
use std::sync::Barrier;

use faircamp_core::{
    Cache,
    CacheOptimization,
    Context,
    PreprocessingError,
    Processing,
    Site
};
use faircamp_core::debug_site;
use faircamp_core::deploy;
use faircamp_core::server;
use faircamp_renderer::Stats;

mod args;
mod cli_reporter;
mod style;

use args::Edition;
use cli_reporter::CliReporter;
use style::{BLUE, MAGENTA, RED, YELLOW};

const DOCS_URL: &str = "https://faircamp.org/docs";

#[derive(PartialEq)]
pub enum PostBuildAction {
    None,
    Deploy,
    Preview {
        ip: Option<IpAddr>,
        port: Option<u16>
    }
}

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

fn handle(args: ArgMatches) -> ExitCode {
    let invocation_time = Utc::now();

    // Handle --docs invocations

    if args.get_flag("docs") {
        if webbrowser::open(DOCS_URL).is_err() {
            eprintln!("Could not open browser for displaying the docs");
            return ExitCode::FAILURE;
        } else {
            return ExitCode::SUCCESS;
        }
    }

    // Prepare/handle --render-tree invocations

    let debug_translations = args.get_flag("debug-translations");
    let theming_widget = args.get_flag("theming-widget");

    let site_dir = match args.get_one::<PathBuf>("site-dir") {
        Some(path) => {
            match dunce::canonicalize(path) {
                Ok(path) => Some(path),
                Err(err) => {
                    eprintln!("The specified site directory does not exist, is inaccessible, or is not a directory ({err})");
                    return ExitCode::FAILURE;
                }
            }
        }
        None => None
    };

    if let Some(site_dir) = &site_dir {
        if args.get_flag("migrate") {
            match faircamp_migrate::migrate_v1_to_v2(&site_dir) {
                Ok(migration) => {
                    let report_path_display = migration.report_path.display();
                    let v2_site_dir_display = migration.site_dir.display();

                    eprintln!("The site has been migrated to {v2_site_dir_display}");
                    eprintln!("The migration report has been written to {report_path_display}");

                    let url = format!("file://{report_path_display}");

                    if webbrowser::open(&url).is_err() {
                        eprintln!("
                            Could not automatically open browser for viewing the migration report.
                            You can manually open the address {url} instead.
                        ");
                    } else {
                        eprintln!("The migration report has been opened in the browser");
                    }

                    return ExitCode::SUCCESS;
                }
                Err(err) => {
                    let message = format!("Migration failed due to a file error ({err})");

                    eprintln!("{message}");

                    return ExitCode::FAILURE;
                }
            }
        } else if !args.get_flag("run-anyway") && faircamp_migrate::detect_v1(&site_dir) {
            let site_dir_display = site_dir.display();

            let faircamp_executable = faircamp_executable();

            let message = formatdoc!("
                It looks like you are processing a Faircamp 1.0 site directory.

                Faircamp can automatically migrate your site directory to 2.0:

                - Your site will be migrated to a new directory
                - Your original site directory will be left untouched
                - Migration is fully automatic
                - All noteworthy changes will be summarized in a report
                - For best results your site should be error-free before migration

                If you want to migrate, run {faircamp_executable} --migrate, for instance:

                {faircamp_executable} --migrate {site_dir_display}

                If you want to process this site as-is (not recommended), re-run your previous command with --run-anyway
            ");

            eprintln!("{message}");

            return ExitCode::FAILURE;
        }
    }

    let build_dir = args.get_one::<PathBuf>("build-dir")
        .as_ref()
        .map(|path| path.to_path_buf())
        .or_else(||
            site_dir
                .as_ref()
                .map(|site_dir| site_dir.join(".faircamp_build"))
        );

    if let Some(tree_file_path) = args.get_one::<PathBuf>("render-tree") {
        let json = match fs::read_to_string(tree_file_path) {
            Ok(json) => json,
            Err(err) => {
                let tree_file_path_display = tree_file_path.display();
                eprintln!("The JSON site tree file {tree_file_path_display} could not be opened, did you specify the correct filename/path? ({err})");
                return ExitCode::FAILURE;
            }
        };

        let proc_site = match serde_json::from_str(&json) {
            Ok(proc_site) => proc_site,
            Err(err) => {
                eprintln!("The JSON site tree file could not be deserialized:\n{err}");
                return ExitCode::FAILURE;
            }
        };

        if let Some(build_dir) = build_dir {
            // Rendering itself can fail when the filenames of user assets collide
            // with assets used by faircamp.
            if let Err(err) = faircamp_renderer::render(
                &build_dir,
                debug_translations,
                invocation_time,
                &proc_site,
                theming_widget
            ) {
                eprintln!("{err}");
                return ExitCode::FAILURE;
            }

            // TODO: Preview etc. is missing here for now, add eventually.

            return ExitCode::SUCCESS;
        } else {
            let tree_file_path_display = tree_file_path.display();

            let faircamp_executable = faircamp_executable();

            let message = formatdoc!("
                A build directory must be specified in conjunction with the --render-tree option.

                To implicitly use the default build directory (.faircamp_build) inside a site directory use:
                {faircamp_executable} --render-tree {tree_file_path_display} <SITE_DIR>

                To explicity specify the build directory use:
                {faircamp_executable} --build-dir <BUILD_DIR> --render-tree {tree_file_path_display}
            ");

            eprintln!("{message}");

            return ExitCode::FAILURE;
        }
    }

    // Handle the remainder of (less exceptional) invocations

    // If we reach this point, --render-tree was not specified and we know
    // that clap has enforced presence of the site directory (and thereby
    // also build directory).
    let build_dir = build_dir.unwrap();
    let site_dir = site_dir.unwrap();

    let cache_dir = args.get_one::<PathBuf>("cache-dir")
        .as_ref()
        .map(|path| path.to_path_buf())
        .unwrap_or_else(|| site_dir.join(".faircamp_cache"));

    let exclude_patterns = args.get_many::<String>("exclude")
        .map(|patterns| patterns.cloned().collect())
        .unwrap_or_else(|| Vec::new());

    let include_patterns = args.get_many::<String>("include")
        .map(|patterns| patterns.cloned().collect())
        .unwrap_or_else(|| Vec::new());

    let context = Context {
        build_dir,
        cache_dir,
        exclude_patterns,
        include_patterns,
        site_dir
    };

    let deploy_destination = args.get_one::<String>("deploy-destination").cloned();

    if args.get_flag("verbose") {
        // TODO: Enable info (or even debug) level reporting using env_logger?
    }

    let post_build_action = if args.get_flag("deploy") {
        if args.get_flag("preview") {
            panic!("Provided options --deploy and --preview are mutually exclusive.")
        } else {
            PostBuildAction::Deploy
        }
    } else if args.get_flag("preview") {
        PostBuildAction::Preview {
            ip: args.get_one::<IpAddr>("preview-ip").copied(),
            port: args.get_one::<u16>("preview-port").copied()
        }
    } else {
        PostBuildAction::None
    };

    let processing = Processing::new(CliReporter);

    let mut cache = match Cache::retrieve(
        &context,
        &processing
    ) {
        Ok(cache) => cache,
        Err(err) => {
            let cache_dir = context.cache_dir.display();
            let message = formatdoc!("
                Cache retrieval failed due to an io error ({err}).
                This means that a file or folder inside the cache, or even the cache folder itself, could not be deleted or written to.
                Ensure that the cache directory {cache_dir} is accessible and writeable, then try again.
            ");
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };

    if args.get_flag("analyze-cache") {
        cache.report_stale(&processing);
        return ExitCode::SUCCESS;
    }

    if args.get_flag("optimize-cache") {
        match cache.optimize(
            &context.cache_dir,
            invocation_time,
            CacheOptimization::Immediate,
            &processing
        ) {
            Ok(()) => {
                return ExitCode::SUCCESS;
            }
            Err(err) => {
                let cache_dir = context.cache_dir.display();
                let message = formatdoc!("
                    Cache optimization failed due to an io error ({err}).
                    This means that a file or folder inside the cache, or even the cache folder itself, could not be deleted or written to.
                    Ensure that the cache directory {cache_dir} is accessible and writeable, then try again.
                ");
                eprintln!("{message}");
                return ExitCode::FAILURE;
            }
        }
    }

    if args.get_flag("wipe-all") || args.get_flag("wipe-build") || args.get_flag("wipe-cache") {
        if args.get_flag("wipe-build") || args.get_flag("wipe-all") {
            println!("The build directory was wiped, as requested");
            let _ = fs::remove_dir_all(&context.build_dir);
        }
        if args.get_flag("wipe-cache") || args.get_flag("wipe-all") {
            println!("The cache directory was wiped, as requested");
            let _ = fs::remove_dir_all(&context.cache_dir);
        }
        println!("No further actions are performed due to requested wipe operation(s)");
        return ExitCode::SUCCESS;
    }

    cache.mark_all_stale(invocation_time);

    println!("You can safely terminate faircamp at any point (using Ctrl+C) - all progress is continuously saved and new builds always continue where the previous build left off.");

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
            return ExitCode::FAILURE;
        }
    };

    if args.get_flag("debug") {
        debug_site(&site);
        return ExitCode::SUCCESS;
    }

    let check = site.check();

    if !check.criticals.is_empty() {
        for error in &check.criticals {
            eprintln!("{error}");
        }

        eprintln!("The build has been aborted because unrecoverable errors were encountered, these must be resolved and cannot be ignored.");
        return ExitCode::FAILURE;
    }

    if !check.errors.is_empty() {
        println!("");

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

        println!("");
    }

    if !check.warnings.is_empty() {
        println!("");

        for warning in &check.warnings {
            println!("{YELLOW}warning{YELLOW:#}: {warning}");
        }

        println!("");
    }

    if !check.recommendations.is_empty() {
        println!("");

        for recommendation in &check.recommendations {
            println!("{MAGENTA}recommendation{MAGENTA:#}: {recommendation}");
        }

        println!("");
    }

    // TODO: Re-evaluate sensibility of ignore_errors flag existing, the needs/pros/cons of stopping builds b/c of errors
    if !check.errors.is_empty() && !args.get_flag("ignore-errors") {
        eprintln!("Build was aborted because errors were encountered while reading the site.");
        eprintln!("You can run faircamp with --ignore-errors if you want to build in spite of errors.");
        return ExitCode::FAILURE;
    }

    // Preprocess the site, writing all required and requested assets
    // (audio, zip archives, images) to the cache directory, producing
    // the "processed site tree" that references all preprocessed text and
    // assets with absolute paths, ready to be passed on to rendering.
    let mut proc_site = match faircamp_core::preprocess(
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

            return ExitCode::FAILURE;
        }
    };

    if let Some(tree_file_path) = args.get_one::<PathBuf>("export-tree") {
        let json = serde_json::to_string_pretty(&proc_site).unwrap();
        fs::write(tree_file_path, json).unwrap();
        return ExitCode::SUCCESS;
    }

    // Allows to force-disable clean urls even if set in the site manifest
    // settings (especially to enable automated, archivable builds)
    if args.get_flag("no-clean-urls") {
        proc_site.clean_urls = false;
    }

    // Rendering itself can fail when the filenames of user assets collide
    // with assets used by faircamp.
    match faircamp_renderer::render(
        &context.build_dir,
        debug_translations,
        invocation_time,
        &proc_site,
        theming_widget
    ) {
        Ok(stats) => print_stats(invocation_time, stats),
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::FAILURE;
        }
    }

    if let Err(err) = cache.lock().unwrap().optimize(
        &context.cache_dir,
        invocation_time,
        site.cache_optimization(),
        &processing
    ) {
        let cache_dir = context.cache_dir.display();
        let message = formatdoc!("
            Cache optimization failed due to an io error ({err}).
            This means that a file or folder inside the cache, or even the cache folder itself, could not be deleted or written to.
            Ensure that the cache directory {cache_dir} is accessible and writeable, then try again.
        ");
        eprintln!("{message}");
        return ExitCode::FAILURE;
    }

    match post_build_action {
        PostBuildAction::None => (),
        PostBuildAction::Deploy => {
            if theming_widget {
                // TODO: But maybe someone *wants* to deploy it to a "live"
                // page, e.g. to ask their bandmates for their color
                // preferences? Follow up again!
                eprintln!("Aborting deploy because --theming-widget is enabled, we probably don't want that on the live page.");
                return ExitCode::FAILURE;
            } else {
                deploy(&context, &deploy_destination);
            }
        }
        PostBuildAction::Preview { ip, port } => {
            if proc_site.clean_urls || theming_widget {
                // Here we serve the preview through an actual http server. In
                // the case of clean urls, so that /foo/ gets resolved
                // to /foo/index.html. In the case of the theming widget,
                // because it can only retain its localStorage state across
                // pages if the origin (in this case http://localhost:xxxx/) is
                // stable (and not file://...).
                match server::serve_preview(
                    &context.build_dir,
                    ip,
                    port
                ) {
                    Ok(url) => {
                        println!("Serving the site preview at {url} (open this address in your browser)");
                        println!("Press Ctrl+C to shut down the preview server (e.g. to perform another build)");

                        if webbrowser::open(&url).is_err() {
                            eprintln!("
                                Could not automatically open browser for previewing the site.
                                You can manually open your browser with the address {url} instead.
                            ");
                        }

                        // Wait for Ctrl+C using the ctrlc crate and Barrier-based blocking
                        let barrier = Arc::new(Barrier::new(2));
                        let barrier_clone = Arc::clone(&barrier);
                        ctrlc::set_handler(move || { barrier_clone.wait(); }).unwrap();
                        barrier.wait();

                        return ExitCode::SUCCESS
                    }
                    Err(err) => {
                        eprintln!("Could not open preview server: {err}");
                        return ExitCode::FAILURE
                    }
                }
            } else {
                // We don't need an actively running server to preview a build
                // without clean urls, we can just open everything directly in
                // a browser.
                let local_file_url = context.build_dir.join("index.html");
                let url = local_file_url.to_string_lossy();

                if webbrowser::open(&url).is_err() {
                    eprintln!("
                        Could not automatically open browser for previewing the site.
                        You can manually open your browser with the address {url} instead.
                    ");
                }
            }
        }
    }

    ExitCode::SUCCESS
}

pub fn handle_cli_only() -> ExitCode {
    let args = args::parse(Edition::CommandLine);

    handle(args)
}

pub fn handle_desktop() -> Option<ExitCode> {
    let args = args::parse(Edition::Desktop);

    if args.args_present() {
        Some(handle(args))
    } else {
        None
    }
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
