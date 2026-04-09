// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use rfd::FileDialog;
use slint::{
    ComponentHandle,
    ModelRc,
    SharedString,
    VecModel
};
use slint::platform::WindowEvent;

use crate::{
    BookmarkData,
    Globals,
    LauncherState,
    LauncherWindow
};
use crate::open_editor;
use crate::open_url;
use crate::spawn_popup;

pub struct Language {
    code: &'static str,
    label: &'static str
}

// All of these need to have a correctly laid out directory in the
// translations/desktop folder, otherwise when selecting a language without
// that, there is a crash at runtime.
const LANGUAGES: [Language; 2] = [
    Language { code: "en", label: "English" },
    Language { code: "de", label: "Deutsch" }
];

pub fn languages() -> ModelRc<SharedString> {
    let mut languages = Vec::new();

    for language in LANGUAGES {
        languages.push(SharedString::from(language.label));
    }

    Rc::new(VecModel::from(languages.clone())).into()
}

pub fn run() {
    let launcher_state = LauncherState::retrieve_or_initialize();

    let launcher_state = Arc::new(launcher_state);

    let launcher_window = LauncherWindow::new().unwrap();

    let active_language_code = launcher_state.get_language_code();

    slint::select_bundled_translation(&active_language_code).unwrap();

    launcher_window.set_languages(languages());

    let active_language = LANGUAGES
        .iter()
        .find(|language| language.code == active_language_code)
        .unwrap();

    launcher_window.set_active_language(active_language.label.into());

    let launcher_state_clone = Arc::clone(&launcher_state);
    let launcher_window_weak = launcher_window.as_weak();
    launcher_window.on_switch_language(move |language_label| {
        let launcher_window = launcher_window_weak.unwrap();

        let language = LANGUAGES
            .iter()
            .find(|language| language.label == language_label.as_str())
            .unwrap();

        slint::select_bundled_translation(language.code).unwrap();
        launcher_window.set_active_language(language.label.into());
        launcher_state_clone.set_language(language.code.to_string());
    });

    let mut bookmarks: Vec<BookmarkData> = launcher_state.site_bookmarks
        .lock()
        .unwrap()
        .iter()
        .map(|site_bookmark| BookmarkData::from(site_bookmark))
        .collect::<Vec<_>>();

    let bookmarks_model = Rc::new(VecModel::from(bookmarks.clone()));
    launcher_window.set_bookmarks(bookmarks_model.into());

    launcher_window.on_close(|| slint::quit_event_loop().unwrap());

    launcher_window.on_create_new_site({
        let launcher_state_clone = Arc::clone(&launcher_state);
        let launcher_window_weak = launcher_window.as_weak();

        move || {
            let dir_option = FileDialog::new().pick_folder();

            if let Some(dir) = dir_option {
                let launcher_window = launcher_window_weak.unwrap();
                launcher_window.hide().unwrap();

                launcher_state_clone.add_bookmark(&dir);

                open_editor(dir);
            }
        }
    });

    launcher_window.on_open_in_editor({
        let launcher_state_clone = Arc::clone(&launcher_state);
        let launcher_window_weak = launcher_window.as_weak();

        move |path| {
            let launcher_window = launcher_window_weak.unwrap();
            launcher_window.hide().unwrap();

            launcher_state_clone.bump_bookmark(Path::new(path.as_str()));
            open_editor(PathBuf::from(path.as_str()));
        }
    });

    launcher_window.on_open_in_file_manager({
        move |path| {
            if let Err(err) = opener::open(path.as_str()) {
                let message = format!("Could not open file manager: {err}");
                spawn_popup(&message);
            }
        }
    });

    launcher_window.on_open_existing_site({
        let launcher_state_clone = Arc::clone(&launcher_state);
        let launcher_window_weak = launcher_window.as_weak();

        move || {
            let dir_option = FileDialog::new().pick_folder();

            if let Some(dir) = dir_option {
                let launcher_window = launcher_window_weak.unwrap();
                launcher_window.hide().unwrap();

                launcher_state_clone.add_bookmark(&dir);

                open_editor(dir);
            }
        }
    });

    launcher_window.on_remove({
        let launcher_state_clone = Arc::clone(&launcher_state);
        let launcher_window_weak = launcher_window.as_weak();

        move |path| {
            let launcher_window = launcher_window_weak.unwrap();

            if let Some(index) = bookmarks
                .iter()
                .position(|bookmark| bookmark.path == path)
            {
                bookmarks.remove(index);
                let bookmarks_model = Rc::new(VecModel::from(bookmarks.clone()));
                launcher_window.set_bookmarks(bookmarks_model.into());
                launcher_state_clone.remove_bookmark(Path::new(path.as_str()));
            }
        }
    });

    launcher_window.global::<Globals>().on_open_url(open_url);

    launcher_window.show().unwrap();

    slint::run_event_loop_until_quit().unwrap();
}
