// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::{ComponentHandle, SharedString};

use crate::PopupWindow;

pub fn spawn_from_side_thread(text: impl Into<SharedString>) {
    let text = text.into();

    let spawn = || {
        spawn_from_slint_thread(text)
    };

    slint::invoke_from_event_loop(spawn).unwrap();
}

pub fn spawn_from_slint_thread(text: impl Into<SharedString>) {
    let text = text.into();

    let popup_window = PopupWindow::new().unwrap();

    popup_window.set_text(text);

    popup_window.show().unwrap();
}
