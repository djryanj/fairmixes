// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::ComponentHandle;

use crate::PopupWindow;

pub fn spawn_popup(text: impl AsRef<str>) {
    let popup_window = PopupWindow::new().unwrap();

    popup_window.show().unwrap();

    popup_window.set_text(text.as_ref().into());

    let popup_window_weak = popup_window.as_weak();

    popup_window.on_close(move || {
        let popup_window = popup_window_weak.unwrap();
        popup_window.window().hide().unwrap();
    });
}
