// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use crate::GuiContext;
use crate::popup;

pub fn preview(gui_context: &GuiContext) {
    let site = gui_context.site_ref();

    // TODO: Unmock/follow up
    let theming_widget = false;

    if site.clean_urls() || theming_widget {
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
        // We don't need an actively running server to preview a build
        // without clean urls, we can just open everything directly in
        // a browser.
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
