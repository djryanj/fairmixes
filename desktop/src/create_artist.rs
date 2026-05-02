// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::sync::Arc;

use sanitize_filename::sanitize;
use slint::ComponentHandle;

use faircamp_core::Reporter;
use faircamp_util::deduplicate_filename;

use crate::{
    ActiveView,
    CreateArtist,
    EditorActions,
    EditorState,
    EditorWindow,
    GuiContext
};

pub fn bind_create_artist<R: Reporter + 'static>(
    editor_actions: &EditorActions,
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext<R>>
) {
    let gui_context_moving = Arc::clone(&gui_context);
    let editor_window_weak = editor_window.as_weak();

    editor_actions.on_create_artist(move || {
        let create_artist = CreateArtist::new().unwrap();

        let create_artist_weak = create_artist.as_weak();
        create_artist.on_cancel_clicked(move || {
            let create_artist = create_artist_weak.unwrap();
            create_artist.hide().unwrap();
        });

        let create_artist_weak = create_artist.as_weak();

        let gui_context_moving = Arc::clone(&gui_context_moving);

        let editor_window_weak = editor_window_weak.clone();

        create_artist.on_ok_clicked(move || {
            let create_artist = create_artist_weak.unwrap();

            let name = create_artist.get_name();

            let context = &gui_context_moving.context;

            let mut dir_name = sanitize(&name);
            let mut path = context.site_dir.join(&dir_name);

            while path.exists() {
                dir_name = deduplicate_filename(&dir_name);
                path = context.site_dir.join(&dir_name);
            }

            fs::create_dir(&path).unwrap();

            // Send a once-ignore memo to the watcher thread via mpsc channel,
            // so that the newly created directory does not trigger a (noop) update
            gui_context_moving.bypass_watcher(path.clone());

            let manifest_path = path.join("artist.eno");

            let eno = format!("artist.name: {name}");

            fs::write(manifest_path, eno).unwrap();

            // TODO: Programmatically create the artist so that it is present
            // in the site tree when we open it in the active view! (also we
            // need to .set_artist(artist) so we need an Artist handle anyhow)

            create_artist.hide().unwrap();

            let editor_window = editor_window_weak.unwrap();

            editor_window.global::<EditorState>().set_active_view(ActiveView::Artist);
        });

        create_artist.show().unwrap();
    });
}
