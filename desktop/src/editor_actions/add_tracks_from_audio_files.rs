// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::sync::Arc;

use rfd::FileDialog;
use slint::ComponentHandle;

use faircamp_util::deduplicate_filename;

use crate::{
    GuiContext,
    EditorActions,
    EditorState,
    EditorWindow,
    NavigationItemType
};
use crate::navigation_data;

pub fn bind_add_tracks_from_audio_files(
    editor_actions: &EditorActions,
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext>
) {
    let editor_window_weak = editor_window.as_weak();
    let gui_context = Arc::clone(&gui_context);

    editor_actions.on_add_tracks_from_audio_files(move |source_path, source_type| {
        let context = &gui_context.context;

        let files_option = FileDialog::new()
            .add_filter(
                "Supported audio (.aif|.aifc|.aiff|.alac|.flac|.mp3|.ogg|.opus|.wav)",
                &["aif", "aifc", "aiff", "alac", "flac", "mp3", "ogg", "opus", "wav"]
            )
            .pick_files();

        if let Some(absolute_paths) = files_option && !absolute_paths.is_empty() {
            let containing_dir = context.site_dir.join(&source_path);

            if source_type == NavigationItemType::Multitrack {
                // Inside a multitrack directory we can directly add all
                // audio files next to each other

                for absolute_path in absolute_paths {
                    let mut track_filename = absolute_path
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .to_string();

                    let mut track_path = containing_dir.join(&track_filename);

                    while track_path.exists() {
                        track_filename = deduplicate_filename(&track_filename);
                        track_path.set_file_name(&track_filename);
                    }

                    gui_context.bypass_watcher(track_path.clone());

                    // TODO: Can fail in edge cases, handle eventually
                    fs::copy(absolute_path, track_path).unwrap();
                }
            } else /* if source_type = NavigationItemType::TrackGroup */ {
                // Inside a track group directory we need to wrap each audio file
                // into its own track directory

                for absolute_path in absolute_paths {
                    let mut track_dir_name = absolute_path
                        .file_stem()
                        .unwrap()
                        .to_string_lossy()
                        .to_string();

                    let mut track_dir = containing_dir.join(&track_dir_name);

                    while track_dir.exists() {
                        track_dir_name = deduplicate_filename(&track_dir_name);
                        track_dir.set_file_name(&track_dir_name);
                    }

                    gui_context.bypass_watcher(track_dir.clone());

                    // TODO: Can fail in edge cases, handle eventually
                    fs::create_dir(&track_dir).unwrap();

                    let track_file_name = absolute_path
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .to_string();

                    let track_path = track_dir.join(&track_file_name);

                    gui_context.bypass_watcher(track_path.clone());

                    // TODO: Can fail in edge cases, handle eventually
                    fs::copy(absolute_path, track_path).unwrap();
                }
            }

            gui_context.update_from_filesystem(containing_dir);

            // Update navigation
            let site = gui_context.site_ref();

            let editor_window = editor_window_weak.unwrap();
            let editor_state = editor_window.global::<EditorState>();

            let navigation_data = navigation_data(context, &site);
            editor_state.set_navigation(navigation_data);

            // TODO: If the thing we are adding tracks to is currently being
            // viewed, we do not yet update the active view/pane state to
            // handle that (i.e. by updating it if needed).
        }
    });
}
