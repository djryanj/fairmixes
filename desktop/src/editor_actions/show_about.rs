// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use slint::ComponentHandle;

use faircamp_version::VERSION_ADAPTIVE_PATCH;

use crate::{
    AboutWindow,
    EditorActions,
    Globals,
    GuiContext
};
use crate::open_url;
use crate::splash_image;

pub fn bind_show_about(
    editor_actions: &EditorActions,
    gui_context: &Arc<GuiContext>
) {
    let editor_config = gui_context.editor_config.clone();
    editor_actions.on_show_about(move || {
        let about_window = AboutWindow::new().unwrap();

        about_window.set_version(VERSION_ADAPTIVE_PATCH.into());
        about_window.global::<Globals>().on_open_url(open_url);
        about_window.on_splash_image(|| splash_image());

        {
            let editor_config = editor_config.lock().unwrap();

            let font_size = match editor_config.font_size() {
                Some(font_size) => *font_size,
                None => 0.0
            };

            about_window.set_font_size(font_size);
        }

        about_window.show().unwrap();
    });
}
