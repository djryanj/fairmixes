// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::net::IpAddr;
use std::path::Path;
use std::sync::{Arc, Barrier};

use anstream::eprintln;
use clap::ArgMatches;

use faircamp_core::ProcSite;
use faircamp_core::server;

use crate::perform_build;

pub fn handle_preview(preview_matches: &ArgMatches) -> Result<(), ()> {
    let (context, proc_site) = perform_build(preview_matches)?;

    perform_preview(
        &context.build_dir,
        preview_matches,
        &proc_site
    )?;

    Ok(())
}

pub fn perform_preview(
    build_dir: &Path,
    matches: &ArgMatches,
    proc_site: &ProcSite
) -> Result<(), ()> {
    let ip = matches.get_one::<IpAddr>("ip").cloned();
    let port = matches.get_one::<u16>("port").cloned();

    if proc_site.clean_urls || matches.get_flag("theming-widget") || matches.get_flag("force-server") {
        // Here we serve the preview through an actual http server. In
        // the case of clean urls, so that /foo/ gets resolved
        // to /foo/index.html. In the case of the theming widget,
        // because it can only retain its localStorage state across
        // pages if the origin (in this case http://localhost:xxxx/) is
        // stable (and not file://...).
        match server::serve_preview(
            build_dir,
            ip,
            port
        ) {
            Ok(url) => {
                eprintln!("Serving the site preview at {url} (open this address in your browser)");
                eprintln!("Press Ctrl+C to shut down the preview server (e.g. to perform another build)");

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
            }
            Err(err) => {
                eprintln!("Could not open preview server: {err}");
                return Err(());
            }
        }
    } else {
        // We don't need an actively running server to preview a build
        // without clean urls, we can just open everything directly in
        // a browser.
        let local_file_url = build_dir.join("index.html");
        let url = local_file_url.to_string_lossy();

        if webbrowser::open(&url).is_err() {
            eprintln!("
                Could not automatically open browser for previewing the site.
                You can manually open your browser with the address {url} instead.
            ");
        }
    }

    Ok(())
}
