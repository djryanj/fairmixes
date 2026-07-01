// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::sync::Arc;

use sanitize_filename::sanitize;
use slint::ComponentHandle;

use faircamp_util::deduplicate_filename;

use crate::{EditorActions, EditorState, GuiContext};
use crate::navigation_data;

pub fn bind_create_track(
    editor_actions: &EditorActions,
    gui_context: &Arc<GuiContext>
) {
    let gui_context = Arc::clone(&gui_context);

    editor_actions.on_create_track(move |source_path, title| {
        let context = &gui_context.context;

        let mut track_dir_title = sanitize(&title);

        let containing_dir = context.site_dir.join(source_path);
        let mut track_dir = containing_dir.join(&track_dir_title);

        while track_dir.exists() {
            track_dir_title = deduplicate_filename(&track_dir_title);
            track_dir.set_file_name(&track_dir_title);
        }

        let manifest_path = track_dir.join("track.eno");
        let eno = format!("track.title: {title}");

        // Send a once-ignore memo to the watcher thread via mpsc channel, so
        // that the newly created directory and manifest do not trigger a
        // (noop) update
        gui_context.bypass_watcher(track_dir.clone());

        // TODO: These can fail in edge cases, handle eventually
        fs::create_dir(&track_dir).unwrap();
        fs::write(manifest_path, eno).unwrap();

        gui_context.update_from_filesystem(containing_dir);

        // Update navigation

        let site = gui_context.site_ref();

        let editor_window = gui_context.editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        let navigation_data = navigation_data(context, &site);
        editor_state.set_navigation(navigation_data);
    });
}
