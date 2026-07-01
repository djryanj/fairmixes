// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::sync::Arc;

use rfd::FileDialog;
use sanitize_filename::sanitize;
use slint::ComponentHandle;

use faircamp_util::deduplicate_filename;

use crate::{
    GuiContext,
    EditorActions,
    EditorState,
    EditorWindow
};
use crate::navigation_data;

pub fn bind_create_release_from_audio_files(
    editor_actions: &EditorActions,
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext>
) {
    let editor_window_weak = editor_window.as_weak();
    let gui_context = Arc::clone(&gui_context);

    editor_actions.on_create_release_from_audio_files(move |source_path, title| {
        let context = &gui_context.context;

        let files_option = FileDialog::new()
            .add_filter(
                "Supported audio (.aif|.aifc|.aiff|.alac|.flac|.mp3|.ogg|.opus|.wav)",
                &["aif", "aifc", "aiff", "alac", "flac", "mp3", "ogg", "opus", "wav"]
            )
            .pick_files();

        if let Some(absolute_paths) = files_option && !absolute_paths.is_empty() {
            let mut release_dir_name = sanitize(&title);

            let containing_dir = context.site_dir.join(source_path);
            let mut release_dir = containing_dir.join(&release_dir_name);

            while release_dir.exists() {
                release_dir_name = deduplicate_filename(&release_dir_name);
                release_dir.set_file_name(&release_dir_name);
            }

            gui_context.bypass_watcher(release_dir.clone());

            // TODO: Can fail in edge cases, handle eventually
            fs::create_dir(&release_dir).unwrap();

            for absolute_path in absolute_paths {
                let mut target_filename = absolute_path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_string();

                let mut target_path = release_dir.join(&target_filename);

                while target_path.exists() {
                    target_filename = deduplicate_filename(&target_filename);
                    target_path.set_file_name(&target_filename);
                }

                gui_context.bypass_watcher(target_path.clone());

                // TODO: Can fail in edge cases, handle eventually
                fs::copy(absolute_path, target_path).unwrap();
            }

            gui_context.update_from_filesystem(containing_dir);

            // Update navigation
            let site = gui_context.site_ref();

            let editor_window = editor_window_weak.unwrap();
            let editor_state = editor_window.global::<EditorState>();

            let navigation_data = navigation_data(context, &site);
            editor_state.set_navigation(navigation_data);
        }
    });
}
