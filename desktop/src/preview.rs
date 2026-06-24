// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use crate::GuiContext;
use crate::popup;

pub fn preview(gui_context: &GuiContext) {
    let server_required = gui_context.last_build.lock().unwrap()
        .as_ref()
        .unwrap()
        .server_required;

    if server_required {
        let preview_url = match gui_context.preview_server_url() {
            Some(url) => url,
            None => {
                match gui_context.start_preview_server() {
                    Ok(url) => url,
                    Err(error) => {
                        popup::spawn_from_side_thread(&error);
                        return;
                    }
                }
            }
        };

        if webbrowser::open(&preview_url).is_err() {
            let message = formatdoc!("
                Could not automatically open browser for previewing the site.
                You can manually open your browser with the address {preview_url} instead.
            ");

            popup::spawn_from_side_thread(&message);
            return;
        }
    } else {
        // Our last build did not have clean urls or the theming widget
        // enabled, so we can just open it directly in the browser
        let local_file_url = gui_context.context.build_dir.join("index.html");
        let url = local_file_url.to_string_lossy();

        if webbrowser::open(&url).is_err() {
            let message = formatdoc!("
                Could not automatically open browser for previewing the site.
                You can manually open your browser with the address {url} instead.
            ");

            popup::spawn_from_side_thread(&message);
            return;
        }
    }
}
