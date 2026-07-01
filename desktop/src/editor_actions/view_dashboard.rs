// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use slint::ComponentHandle;

use crate::{
    DashboardData,
    EditorActions,
    EditorState,
    EditorWindow,
    GuiContext,
    ViewType
};

pub fn bind_view_dashboard(
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext>
) {
    let gui_context = Arc::clone(&gui_context);
    let editor_actions = editor_window.global::<EditorActions>();
    let editor_window_weak = editor_window.as_weak();

    editor_actions.on_view_dashboard(move || {
        let site = gui_context.site_ref();
        let dashboard_data = DashboardData::from(&gui_context, &*site);

        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        editor_state.set_dashboard(dashboard_data);
        editor_state.set_active_view(ViewType::Dashboard);
    });
}
