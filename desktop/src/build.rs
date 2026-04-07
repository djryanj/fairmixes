// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::thread;

use chrono::{DateTime, Utc};
use slint::ComponentHandle;

use faircamp_core::server;
use faircamp_renderer::Stats;

use crate::{
    GuiContext,
    GuiReporter,
    LogWindow
};

pub fn build(gui_context: &Arc<GuiContext<GuiReporter>>) {
    // TODO: Probably not needed, and gui_context above probably can be just a
    // borrow (no arc?)
    let gui_context = Arc::clone(gui_context);

    let invocation_time = Utc::now();

    let log_window = LogWindow::new().unwrap();

    log_window.show().unwrap();

    let log_window_weak = log_window.as_weak();
    gui_context.processing.reporter.set_log_window(Some(log_window_weak));

    let site = gui_context.site_ref();

    thread::spawn(move || {
        let proc_site = {
            // TODO: This bubbles up a potential io::Error now. We should specifically
            // handle this condition instead of just .unwrap()-ing it.
            faircamp_core::preprocess(
                invocation_time,
                &gui_context.cache,
                &gui_context.context,
                &gui_context.processing,
                &site
            ).unwrap()
        };

        let debug_translations = false;
        let theming_widget = false;

        // Rendering itself can fail when the filenames of user assets collide
        // with assets used by faircamp.
        match faircamp_renderer::render(
            &gui_context.context.build_dir,
            debug_translations,
            invocation_time,
            &proc_site,
            theming_widget
        ) {
            Ok(stats) => print_stats(invocation_time, stats),
            Err(err) => {
                eprintln!("{err}");
                return;
            }
        }

        {
            if let Err(err) = gui_context.cache.lock().unwrap().optimize(
                &gui_context.context.cache_dir,
                invocation_time,
                site.cache_optimization(),
                &gui_context.processing
            ) {
                // TODO: Handle error
                todo!();
            }
        }

        if site.clean_urls() || theming_widget {
            let ip = None;
            let port = None;

            let build_dir_moving = gui_context.context.build_dir.clone();

            thread::spawn(move || {
                // Here we serve the preview through an actual http server. In
                // the case of clean urls, so that /foo/ gets resolved
                // to /foo/index.html. In the case of the theming widget,
                // because it can only retain its localStorage state across
                // pages if the origin (in this case http://localhost:xxxx/) is
                // stable (and not file://...).
                server::serve_preview(&build_dir_moving, ip, port);
            });
        } else {
            // We don't need an actively running server to preview a build
            // without clean urls, we can just open everything directly in
            // a browser.
            let local_file_url = gui_context.context.build_dir.join("index.html");
            if webbrowser::open(&local_file_url.to_string_lossy()).is_err() {
                eprintln!("Could not open browser for previewing the site");
                return;
            }
        }
    });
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
