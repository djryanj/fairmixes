// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

pub fn open_url(url: slint::SharedString) {
    if webbrowser::open(url.as_str()).is_err() {
        // TODO: Show graphical popup instead
        eprintln!("Could not open browser");
    }
}
