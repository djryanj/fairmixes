// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-FileCopyrightText: 2025 Sandro Santilli
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::net::IpAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use chrono::{DateTime, Utc};
use indoc::formatdoc;
use log::error;

use faircamp_core::{
    Cache,
    CacheOptimization,
    Catalog,
    Context,
    Processing
};
use faircamp_core::debug_catalog;
use faircamp_core::deploy;
use faircamp_core::server;
use faircamp_renderer::Stats;

mod args;
mod reporter;

use reporter::CliReporter;

const MANUAL_URL: &str = "https://simonrepp.com/faircamp/manual/";

#[derive(PartialEq)]
pub enum PostBuildAction {
    None,
    Deploy,
    Preview {
        ip: Option<IpAddr>,
        port: Option<u16>
    }
}

fn main() -> ExitCode {
    env_logger::Builder::from_default_env().init();

    let invocation_time = Utc::now();

    let args = args::parse();

    // Handle --manual invocations

    if args.get_flag("manual") {
        if webbrowser::open(MANUAL_URL).is_err() {
            eprintln!("Could not open browser for displaying the manual");
            return ExitCode::FAILURE;
        } else {
            return ExitCode::SUCCESS;
        }
    }

    // Prepare/handle --render-tree invocations

    let debug_translations = args.get_flag("debug-translations");
    let theming_widget = args.get_flag("theming-widget");

    let catalog_dir = match args.get_one::<PathBuf>("catalog-dir") {
        Some(path) => {
            match dunce::canonicalize(path) {
                Ok(path) => Some(path),
                Err(err) => {
                    eprintln!("The specified catalog directory does not exist, is inaccessible, or is not a directory ({err})");
                    return ExitCode::FAILURE;
                }
            }
        }
        None => None
    };

    let build_dir = args.get_one::<PathBuf>("build-dir")
        .as_ref()
        .map(|path| path.to_path_buf())
        .or_else(||
            catalog_dir
                .as_ref()
                .map(|catalog_dir| catalog_dir.join(".faircamp_build"))
        );

    if let Some(tree_file_path) = args.get_one::<PathBuf>("render-tree") {
        let json = fs::read_to_string(tree_file_path).unwrap();

        let preprocessed_catalog = serde_json::from_str(&json).unwrap();

        if let Some(build_dir) = build_dir {
            // Rendering itself can fail when the filenames of user assets collide
            // with assets used by faircamp.
            if let Err(err) = faircamp_renderer::render(
                &build_dir,
                &preprocessed_catalog,
                debug_translations,
                invocation_time,
                theming_widget
            ) {
                eprintln!("{err}");
                return ExitCode::FAILURE;
            }

            // TODO: Preview etc. is missing here for now, add eventually.

            return ExitCode::SUCCESS;
        } else {
            let tree_file_path_display = tree_file_path.display();
            let message = formatdoc!("
                A build directory must be specified in conjunction with the --render-tree option.

                To implicitly use the default build directory (.faircamp_build) inside a catalog directory use:
                faircamp --render-tree {tree_file_path_display} [CATALOG_DIR]

                To explicity specify the build directory use:
                faircamp --build-dir [BUILD_DIR] --render-tree {tree_file_path_display}
            ");
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    }

    // Handle the remainder of (less exceptional) invocations

    // If we reach this point, --render-tree was not specified and we know
    // that clap has enforced presence of the catalog directory(and thereby
    // also build directory).
    let build_dir = build_dir.unwrap();
    let catalog_dir = catalog_dir.unwrap();

    let cache_dir = args.get_one::<PathBuf>("cache-dir")
        .as_ref()
        .map(|path| path.to_path_buf())
        .unwrap_or_else(|| catalog_dir.join(".faircamp_cache"));

    let exclude_patterns = args.get_many::<String>("exclude")
        .map(|patterns| patterns.cloned().collect())
        .unwrap_or_else(|| Vec::new());

    let include_patterns = args.get_many::<String>("include")
        .map(|patterns| patterns.cloned().collect())
        .unwrap_or_else(|| Vec::new());

    let context = Context {
        build_dir,
        cache_dir,
        catalog_dir,
        exclude_patterns,
        include_patterns
    };

    let clean_urls = !args.get_flag("no-clean-urls");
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

    let mut cache = Cache::retrieve(&context);

    if args.get_flag("analyze-cache") {
        cache.report_stale();
        return ExitCode::SUCCESS;
    }

    if args.get_flag("optimize-cache") {
        cache.optimize(
            &context,
            invocation_time,
            CacheOptimization::Immediate
        );
        return ExitCode::SUCCESS;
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

    let catalog = match Catalog::read(&mut cache, &context) {
        Ok(catalog) => catalog,
        Err(()) => return ExitCode::FAILURE
    };

    if args.get_flag("debug") {
        debug_catalog(&catalog);
        return ExitCode::SUCCESS;
    }

    let errors = catalog.errors();

    for error in &errors {
        println!("{error}");
    }

    // TODO: Re-evaluate sensibility of ignore_errors flag existing, the needs/pros/cons of stopping builds b/c of errors
    if !errors.is_empty() && !args.get_flag("ignore-errors") {
        eprintln!("Build was aborted because errors were encountered while reading the catalog.");
        eprintln!("You can run faircamp with --ignore-errors if you want to build in spite of errors.");
        return ExitCode::FAILURE;
    }

    let processing = Processing::new(CliReporter);

    // Preprocess the catalog, writing all required and requested assets
    // (audio, zip archives, images) to the cache directory, producing
    // the "processed catalog tree" that references all preprocessed text and
    // assets with absolute paths, ready to be passed on to rendering.
    let preprocessed_catalog = faircamp_core::preprocess(
        invocation_time,
        &mut cache,
        &catalog,
        &context,
        &processing
    );

    if let Some(tree_file_path) = args.get_one::<PathBuf>("export-tree") {
        let json = serde_json::to_string_pretty(&preprocessed_catalog).unwrap();
        fs::write(tree_file_path, json).unwrap();
        return ExitCode::SUCCESS;
    }

    // Rendering itself can fail when the filenames of user assets collide
    // with assets used by faircamp.
    match faircamp_renderer::render(
        &context.build_dir,
        &preprocessed_catalog,
        debug_translations,
        invocation_time,
        theming_widget
    ) {
        Ok(stats) => print_stats(invocation_time, stats),
        Err(err) => {
            error!("{err}");
            return ExitCode::FAILURE;
        }
    }

    cache.optimize(
        &context,
        invocation_time,
        catalog.cache_optimization
    );

    match post_build_action {
        PostBuildAction::None => (),
        PostBuildAction::Deploy => {
            if theming_widget {
                // TODO: But maybe someone *wants* to deploy it to a "live"
                // page, e.g. to ask their bandmates for their color
                // preferences? Follow up again!
                error!("Aborting deploy because --theming-widget is enabled, we probably don't want that on the live page.");
                return ExitCode::FAILURE;
            } else {
                deploy(&context, &deploy_destination);
            }
        }
        PostBuildAction::Preview { ip, port } => {
            if catalog.clean_urls || theming_widget {
                // Here we serve the preview through an actual http server. In
                // the case of clean urls, so that /foo/ gets resolved
                // to /foo/index.html. In the case of the theming widget,
                // because it can only retain its localStorage state across
                // pages if the origin (in this case http://localhost:xxxx/) is
                // stable (and not file://...).
                server::serve_preview(&context.build_dir, ip, port);
            } else {
                // We don't need an actively running server to preview a build
                // without clean urls, we can just open everything directly in
                // a browser.
                let local_file_url = context.build_dir.join("index.html");
                if webbrowser::open(&local_file_url.to_string_lossy()).is_err() {
                    error!("Could not open browser for previewing the site");
                    return ExitCode::FAILURE
                }
            }
        }
    }

    ExitCode::SUCCESS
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
