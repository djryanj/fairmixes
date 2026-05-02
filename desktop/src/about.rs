// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::ComponentHandle;

use crate::{
    Globals,
    EditorActions,
    SplashWindow
};
use crate::open_url;

pub fn bind_show_about(editor_actions: &EditorActions) {
    editor_actions.on_show_about(move || {
        let splash_window = SplashWindow::new().unwrap();

        splash_window.global::<Globals>().on_open_url(open_url);

        splash_window.on_close({
            let splash_window_weak = splash_window.as_weak();
            move || {
                let splash_window = splash_window_weak.unwrap();
                splash_window.window().hide().unwrap();
            }
        });

        splash_window.show().unwrap();
    });
}
