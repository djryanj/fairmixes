// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::ComponentHandle;

use faircamp_version::VERSION_ADAPTIVE_PATCH;

use crate::{
    AboutWindow,
    EditorActions,
    Globals
};
use crate::open_url;
use crate::splash_image;

pub fn bind_show_about(editor_actions: &EditorActions) {
    editor_actions.on_show_about(move || {
        let about_window = AboutWindow::new().unwrap();

        about_window.set_version(VERSION_ADAPTIVE_PATCH.into());

        about_window.global::<Globals>().on_open_url(open_url);

        about_window.on_close({
            let about_window_weak = about_window.as_weak();
            move || {
                let about_window = about_window_weak.unwrap();
                about_window.window().hide().unwrap();
            }
        });

        about_window.on_splash_image(|| splash_image());

        about_window.show().unwrap();
    });
}
