// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::error::Error;
use std::rc::Rc;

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
    LauncherWindow
};
use crate::open_new_site;
use crate::open_url;

// All of these need to have a correctly laid out directory in the
// translations/desktop folder, otherwise when selecting a language without
// that, there is a crash at runtime.
const LANGUAGES: [(&str, &str); 2] = [
    ("en", "English"),
    ("de", "Deutsch")
];

pub fn languages() -> ModelRc<SharedString> {
    let mut languages = Vec::new();

    for language in LANGUAGES {
        languages.push(SharedString::from(language.1));
    }

    Rc::new(VecModel::from(languages.clone())).into()
}

pub fn run() {
    let launcher_window = LauncherWindow::new().unwrap();

    slint::select_bundled_translation("en").unwrap();

    launcher_window.set_languages(languages());

    launcher_window.on_switch_language(|language_label| {
        let language = LANGUAGES
            .iter()
            .find(|language| language.1 == language_label.as_str())
            .unwrap();

        slint::select_bundled_translation(language.0).unwrap();
    });

    let mut bookmarks: Vec<BookmarkData> = Vec::new();

    bookmarks.push(BookmarkData {
        path: String::from("/example/path").into(),
        title: String::from("Example").into()
    });

    bookmarks.push(BookmarkData {
        path: String::from("/example/faircamp/demo").into(),
        title: String::from("Demo").into()
    });

    let bookmarks_model = Rc::new(VecModel::from(bookmarks.clone()));
    launcher_window.set_bookmarks(bookmarks_model.into());

    launcher_window.on_close(|| slint::quit_event_loop().unwrap());

    launcher_window.on_open_in_editor({
        let launcher_window_weak = launcher_window.as_weak();

        move |bookmark| {
            println!("open_in_editor({}) [not yet implemented, quitting]", bookmark.path);
            let launcher_window = launcher_window_weak.unwrap();
            launcher_window.window().dispatch_event(WindowEvent::CloseRequested);
        }
    });

    launcher_window.on_open_in_file_browser({
        move |bookmark| {
            println!("open_in_file_browser({}) [not yet implemented]", bookmark.path);
        }
    });

    launcher_window.on_open_new_site({
        let launcher_window_weak = launcher_window.as_weak();

        move || {
            let dir_option = FileDialog::new().pick_folder();

            if let Some(dir) = dir_option {
                let launcher_window = launcher_window_weak.unwrap();
                launcher_window.hide().unwrap();
                open_new_site(dir);
            }
        }
    });

    launcher_window.on_remove({
        let launcher_window_weak = launcher_window.as_weak();

        move |bookmark| {
            let launcher_window = launcher_window_weak.unwrap();

            if let Some(index) = bookmarks.iter().position(|iterated_bookmark| {
                iterated_bookmark.path == bookmark.path
            }) {
                bookmarks.remove(index);
                let bookmarks_model = Rc::new(VecModel::from(bookmarks.clone()));
                launcher_window.set_bookmarks(bookmarks_model.into());
            }
        }
    });

    launcher_window.global::<Globals>().on_open_url(open_url);

    launcher_window.show().unwrap();

    slint::run_event_loop_until_quit().unwrap();
}
