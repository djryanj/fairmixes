// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use slint::ComponentHandle;

use faircamp_core::Reporter;

use crate::{
    CreateCatalog,
    GuiContext,
    EditorActions,
    EditorWindow
};

pub fn bind_create_catalog<R: Reporter + 'static>(
    editor_actions: &EditorActions,
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext<R>>
) {
    // let gui_context_moving = Arc::clone(&gui_context);
    // let editor_window_weak = editor_window.as_weak();

    editor_actions.on_create_catalog(move || {
        let create_catalog = CreateCatalog::new().unwrap();

        let create_catalog_weak = create_catalog.as_weak();
        create_catalog.on_cancel_clicked(move || {
            let create_catalog = create_catalog_weak.unwrap();
            create_catalog.hide().unwrap();
        });

        let create_catalog_weak = create_catalog.as_weak();
        create_catalog.on_ok_clicked(move || {
            let create_catalog = create_catalog_weak.unwrap();
            create_catalog.hide().unwrap();
        });

        create_catalog.show().unwrap();
    });
}
