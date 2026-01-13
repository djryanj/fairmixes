// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-FileCopyrightText: 2025 Sandro Santilli
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::process::ExitCode;

use log::error;

use faircamp_core::{
    Build,
    Cache,
    CacheOptimization,
    Catalog,
    PostBuildAction
};
use faircamp_core::debug_catalog;
use faircamp_core::deploy;
use faircamp_util::ensure_empty_dir;
use faircamp_core::server;

mod args;

const MANUAL_URL: &str = "https://simonrepp.com/faircamp/manual/";

fn main() -> ExitCode {
    env_logger::Builder::from_default_env().init();

    let args = args::parse();

    if args.get_flag("manual") {
        if webbrowser::open(MANUAL_URL).is_err() {
            error!("Could not open browser for displaying the manual");
            return ExitCode::FAILURE;
        } else {
            return ExitCode::SUCCESS;
        }
    }

    let mut build = Build::new(&args);

    if !build.catalog_dir.is_dir() {
        error!("Configured catalog directory does not exist - aborting build");
        return ExitCode::FAILURE;
    }

    let mut cache = Cache::retrieve(&build);

    if args.get_flag("analyze-cache") {
        cache.report_stale();
        return ExitCode::SUCCESS;
    }

    if args.get_flag("optimize-cache") {
        cache.optimization = CacheOptimization::Immediate;
        cache.maintain(&build);
        return ExitCode::SUCCESS;
    }

    if args.get_flag("wipe-all") || args.get_flag("wipe-build") || args.get_flag("wipe-cache") {
        if args.get_flag("wipe-build") || args.get_flag("wipe-all") {
            println!("The build directory was wiped, as requested");
            let _ = fs::remove_dir_all(&build.build_dir);
        }
        if args.get_flag("wipe-cache") || args.get_flag("wipe-all") {
            println!("The cache directory was wiped, as requested");
            let _ = fs::remove_dir_all(&build.cache_dir);
        }
        println!("No further actions are performed due to requested wipe operation(s)");
        return ExitCode::SUCCESS;
    }

    cache.mark_all_stale(&build.build_begin);

    println!("You can safely terminate faircamp at any point (using Ctrl+C) - all progress is continuously saved and new builds always continue where the previous build left off.");

    let mut catalog = match Catalog::read(&mut build, &mut cache) {
        Ok(catalog) => catalog,
        Err(()) => return ExitCode::FAILURE
    };

    if args.get_flag("debug") {
        debug_catalog(&catalog);
        return ExitCode::SUCCESS;
    }

    ensure_empty_dir(&build.build_dir);

    // Generation of scripts depends on final image assets and paths being
    // available, hence the assets (audio and image files) are the first
    // thing we compute.
    catalog.write_assets(&mut build, &mut cache);

    // Rendering itself can fail when the filenames of user assets collide
    // with assets used by faircamp.
    if let Err(err) = faircamp_renderer::render(&mut build, &catalog) {
        error!("{err}");
        return ExitCode::FAILURE;
    }

    cache.maintain(&build);

    build.print_stats();

    match build.post_build_action {
        PostBuildAction::None => (),
        PostBuildAction::Deploy => {
            if build.theming_widget {
                // TODO: But maybe someone *wants* to deploy it to a "live" page, e.g. to ask their bandmates for their color preferences? Follow up again :)
                error!("Aborting deploy because --theming-widget is enabled, we probably don't want that on the live page.");
                return ExitCode::FAILURE;
            } else {
                deploy(&build);
            }
        }
        PostBuildAction::Preview { ip, port } => {
            if build.clean_urls || build.theming_widget {
                // Here we serve the preview through an actual http server. In
                // the case of clean urls, so that /foo/ gets resolved
                // to /foo/index.html. In the case of the theming widget,
                // because it can only retain its localStorage state across
                // pages if the origin (in this case http://localhost:xxxx/) is
                // stable (and not file://...).
                server::serve_preview(&build.build_dir, ip, port);
            } else {
                // We don't need an actively running server to preview a build
                // without clean urls, we can just open everything directly in
                // a browser.
                let local_file_url = build.build_dir.join("index.html");
                if webbrowser::open(&local_file_url.to_string_lossy()).is_err() {
                    error!("Could not open browser for previewing the site");
                    return ExitCode::FAILURE
                }
            }
        }
    }

    ExitCode::SUCCESS
}
