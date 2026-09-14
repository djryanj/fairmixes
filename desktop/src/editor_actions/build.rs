// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::thread;

use chrono::Utc;
use indoc::{formatdoc, indoc};
use slint::ComponentHandle;

use faircamp_core::PreprocessingError;

use crate::{
    DashboardData,
    EditorActions,
    EditorMode,
    EditorState,
    EditorWindow,
    GuiContext
};
use crate::popup;
use crate::preview;

pub fn bind_build(
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext>
) {
    let editor_actions = editor_window.global::<EditorActions>();
    let editor_window_weak = editor_window.as_weak();

    let gui_context = Arc::clone(gui_context);

    editor_actions.on_build(move |theming_widget| {
        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        if gui_context.context.ffmpeg.is_none() {
            let message = indoc!("
                FFmpeg could not be found. This is likely a problem with your
                installation. If you built Faircamp yourself, make sure to
                install ffmpeg on your system. You can also compile faircamp with
                --features use-bundled-ffmpeg and place an ffmpeg executable
                next to the faircamp executable if you prefer not to install
                ffmpeg system-wide.
            ");

            popup::spawn_from_slint_thread(message);

            return;
        }

        gui_context.processing.reset();

        editor_state.set_mode(EditorMode::Build);

        let invocation_time = Utc::now();

        let gui_context = Arc::clone(&gui_context);
        let editor_window_weak = editor_window.as_weak();

        thread::spawn(move || {
            let site = gui_context.site_ref();

            let editor_window_weak_clone = editor_window_weak.clone();
            let enable_edit_mode = move || {
                let editor_window = editor_window_weak_clone.unwrap();
                let editor_state = editor_window.global::<EditorState>();

                editor_state.set_mode(EditorMode::Edit);
            };

            let check = site.check();

            if !check.criticals.is_empty() {
                let message = indoc!("
                    The build has been aborted because unrecoverable errors were encountered, these must be resolved and cannot be ignored.
                    See the respective messages on the dashboard for directions.
                ");

                popup::spawn_from_side_thread(message);

                slint::invoke_from_event_loop(enable_edit_mode).unwrap();

                return;
            }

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

            // Rendering itself can fail when the filenames of user assets collide
            // with assets used by faircamp.
            match faircamp_renderer::render(
                &gui_context.context.build_dir,
                debug_translations,
                invocation_time,
                &proc_site,
                theming_widget
            ) {
                Ok(stats) => {
                    let server_required = proc_site.clean_urls || theming_widget;

                    gui_context.register_last_build(
                        invocation_time,
                        server_required,
                        stats
                    );
                }
                Err(err) => {
                    let message = formatdoc!("
                        Rendering failed due to an error:
                        {err}
                    ");

                    popup::spawn_from_side_thread(&message);

                    slint::invoke_from_event_loop(enable_edit_mode).unwrap();

                    return;
                }
            }

            let enable_edit_mode_and_set_previewable = {
                let editor_window_weak = editor_window_weak.clone();
                let gui_context = Arc::clone(&gui_context);
                let site = Arc::clone(&site);

                move || {
                    let editor_window = editor_window_weak.unwrap();
                    let editor_state = editor_window.global::<EditorState>();

                    let dashboard_data = DashboardData::from(&gui_context, &site);

                    editor_state.set_dashboard(dashboard_data);
                    editor_state.set_mode(EditorMode::Edit);
                    editor_state.set_previewable(true);
                    editor_window.invoke_notify_built();
                }
            };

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

                    Note that in spite of this, the build finished successfully. This error only occured in the following cache optimization phase.
                ");

                popup::spawn_from_side_thread(&message);

                slint::invoke_from_event_loop(enable_edit_mode_and_set_previewable).unwrap();

                return;
            }

            slint::invoke_from_event_loop(enable_edit_mode_and_set_previewable).unwrap();

            if gui_context.processing.cancelled() {
                return;
            }

            if gui_context.editor_config.lock().unwrap().auto_preview() {
                preview(&gui_context);
            }
        });
    });
}
