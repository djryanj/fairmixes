// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::thread;

use chrono::{DateTime, Utc};
use indoc::formatdoc;
use slint::ComponentHandle;

use faircamp_core::PreprocessingError;
use faircamp_core::server;
use faircamp_renderer::Stats;

use crate::{
    ActiveMode,
    EditorActions,
    EditorState,
    EditorWindow,
    GuiContext
};
use crate::popup;

pub fn bind_build(
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext>
) {
    let editor_actions = editor_window.global::<EditorActions>();
    let editor_window_weak = editor_window.as_weak();

    let gui_context = Arc::clone(gui_context);

    editor_actions.on_build(move || {
        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        gui_context.processing.reset();

        editor_state.set_active_mode(ActiveMode::Build);

        let invocation_time = Utc::now();

        let gui_context = Arc::clone(&gui_context);
        let editor_window_weak = editor_window.as_weak();

        thread::spawn(move || {
            let site = gui_context.site_ref();

            let enable_edit_mode = move || {
                let editor_window = editor_window_weak.unwrap();
                let editor_state = editor_window.global::<EditorState>();

                editor_state.set_active_mode(ActiveMode::Edit);
            };

            let proc_site = match faircamp_core::preprocess(
                invocation_time,
                &gui_context.cache,
                &gui_context.context,
                &gui_context.processing,
                &site
            ) {
                Ok(proc_site) => proc_site,
                Err(preprocessing_error) => {
                    match preprocessing_error {
                        PreprocessingError::Cancelled => (),
                        PreprocessingError::DecodingError(error) => {
                            let message = formatdoc!("
                                Preprocessing failed due to an error that occured while decoding an audio file ({error}).
                                Ensure that the file is readable and properly encoded, then try again.
                            ");

                            popup::spawn_from_side_thread(&message);
                        }
                        PreprocessingError::FilesystemError(error) => {
                            let build_dir = gui_context.context.build_dir.display();
                            let cache_dir = gui_context.context.cache_dir.display();
                            let site_dir = gui_context.context.site_dir.display();

                            let message = formatdoc!("
                                Preprocessing the site failed due to an io error ({error}).
                                This means that a file or folder operation inside the site,  cache or build directory failed.
                                Ensure that all three are accessible and readable/writable, then try again:

                                Build directory: {build_dir}
                                Cache directory: {cache_dir}
                                Catalog directory: {site_dir}
                            ");

                            popup::spawn_from_side_thread(&message);
                        }
                    }

                    slint::invoke_from_event_loop(enable_edit_mode).unwrap();

                    return;
                }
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
                    let message = formatdoc!("
                        Rendering failed due to an error:
                        {err}
                    ");

                    popup::spawn_from_side_thread(&message);
                    return;
                }
            }

            if let Err(err) = gui_context.cache.lock().unwrap().optimize(
                &gui_context.context.cache_dir,
                invocation_time,
                site.cache_optimization(),
                &gui_context.processing
            ) {
                let cache_dir = gui_context.context.cache_dir.display();
                let message = formatdoc!("
                    Cache optimization failed due to an io error ({err}).
                    This means that a file or folder inside the cache, or even the cache folder itself, could not be deleted or written to.
                    Ensure that the cache directory {cache_dir} is accessible and writeable, then try again.
                ");

                popup::spawn_from_side_thread(&message);
                return;
            }

            if gui_context.processing.cancelled() {
                slint::invoke_from_event_loop(enable_edit_mode).unwrap();
                return;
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
                    if let Err(err) = server::serve_preview(&build_dir_moving, ip, port) {
                        popup::spawn_from_side_thread(err);
                    }
                });
            } else {
                // We don't need an actively running server to preview a build
                // without clean urls, we can just open everything directly in
                // a browser.
                let local_file_url = gui_context.context.build_dir.join("index.html");
                let url = local_file_url.to_string_lossy();

                if webbrowser::open(&url).is_err() {
                    let message = formatdoc!("
                        Could not automatically open browser for previewing the site.
                        You can manually open your browser with the address {url} instead.
                    ");

                    popup::spawn_from_side_thread(&message);
                    return;
                }
            }

            slint::invoke_from_event_loop(enable_edit_mode).unwrap();
        });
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
