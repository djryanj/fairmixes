// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::sync::Arc;

use slint::ComponentHandle;

use faircamp_core::SourcePath;

use crate::{EditorActions, EditorState, GuiContext};
use crate::navigation_data;

pub fn bind_delete(editor_actions: &EditorActions, gui_context: &Arc<GuiContext>) {
    let gui_context = Arc::clone(&gui_context);

    editor_actions.on_delete(move |source_path_shared| {
        let context = &gui_context.context;

        let source_path = SourcePath::new(source_path_shared.to_string());
        let containing_source_path = source_path.parent_source_path_unchecked();

        let path_to_delete = context.site_dir
            .join(source_path.filesystem_relative());

        let containing_dir = context.site_dir
            .join(containing_source_path.filesystem_relative());

        if path_to_delete.is_dir() {
            gui_context.bypass_watcher(path_to_delete.clone());
            let _ = fs::remove_dir_all(&path_to_delete);
        } else if path_to_delete.is_file() {
            gui_context.bypass_watcher(path_to_delete.clone());
            let _ = fs::remove_file(&path_to_delete);
        } else {
            return;
        }

        gui_context.update_from_filesystem(containing_dir);

        // Update navigation

        let site = gui_context.site_ref();

        let editor_window = gui_context.editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        let navigation_data = navigation_data(context, &site);
        editor_state.set_navigation(navigation_data);

        // TODO: If the thing we are deleting is the thing we are currently
        // viewing, we do not yet update the active view/pane state to handle
        // that (i.e. by switching to the dashboard or some parent item, or
        // just empty screen).
    });
}
