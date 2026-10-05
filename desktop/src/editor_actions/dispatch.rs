// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::ComponentHandle;
use slint::platform::{Key, WindowEvent};

use crate::{EditorActions, EditorWindow};

pub fn bind_dispatch(editor_window: &EditorWindow) {
    let editor_actions = editor_window.global::<EditorActions>();

    let editor_window_weak = editor_window.as_weak();
    editor_actions.on_dispatch_shift_tab(move || {
        let editor_window = editor_window_weak.unwrap();
        let window = editor_window.window();

        window.dispatch_event(WindowEvent::KeyPressed { text: Key::Shift.into() });
        window.dispatch_event(WindowEvent::KeyPressed { text: Key::Tab.into() });
        window.dispatch_event(WindowEvent::KeyReleased { text: Key::Tab.into() });
        window.dispatch_event(WindowEvent::KeyReleased { text: Key::Shift.into() });
    });

    let editor_window_weak = editor_window.as_weak();
    editor_actions.on_dispatch_tab(move || {
        let editor_window = editor_window_weak.unwrap();
        let window = editor_window.window();

        window.dispatch_event(WindowEvent::KeyPressed { text: Key::Tab.into() });
        window.dispatch_event(WindowEvent::KeyReleased { text: Key::Tab.into() });
    });
}
