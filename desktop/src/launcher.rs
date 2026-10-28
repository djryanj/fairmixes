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

use faircamp_version::VERSION_ADAPTIVE_PATCH;

use crate::{
    BookmarkData,
    LauncherActions,
    LauncherConfig,
    LauncherWindow
};
use crate::open_editor;
use crate::open_migrator;
use crate::open_url;
use crate::popup;
use crate::splash_image;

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

pub fn open_editor_or_migrator(
    launcher_config: &Arc<LauncherConfig>,
    site_dir: PathBuf
) {
    if faircamp_migrate::detect_v1(&site_dir) {
        let launcher_config = Arc::clone(launcher_config);

        open_migrator(launcher_config, site_dir);
    } else {
        let editor_config = Arc::clone(&launcher_config.editor_config);

        open_editor(editor_config, site_dir);
    }
}

pub fn run() {
    let launcher_config = LauncherConfig::retrieve_or_initialize();
    let launcher_config = Arc::new(launcher_config);

    let launcher_window = LauncherWindow::new().unwrap();

    let launcher_actions = launcher_window.global::<LauncherActions>();

    let active_language_code = launcher_config.language();

    slint::select_bundled_translation(&active_language_code).unwrap();

    launcher_window.set_languages(languages());
    launcher_window.set_version(VERSION_ADAPTIVE_PATCH.into());

    let active_language = LANGUAGES
        .iter()
        .find(|language| language.code == active_language_code)
        .unwrap();

    launcher_window.set_active_language(active_language.label.into());

    {
        let launcher_config = Arc::clone(&launcher_config);
        let launcher_window_weak = launcher_window.as_weak();

        {
            let editor_config = launcher_config.editor_config.lock().unwrap();

            let font_size = match editor_config.font_size() {
                Some(font_size) => *font_size,
                None => 0.0
            };

            launcher_window.set_font_size(font_size);
        }

        launcher_actions.on_change_language(move |language_label| {
            let launcher_window = launcher_window_weak.unwrap();

            let language = LANGUAGES
                .iter()
                .find(|language| language.label == language_label.as_str())
                .unwrap();

            slint::select_bundled_translation(language.code).unwrap();
            launcher_window.set_active_language(language.label.into());
            launcher_config.set_language(language.code.to_string());
        });
    }

    let mut bookmarks: Vec<BookmarkData> = launcher_config.site_bookmarks
        .lock()
        .unwrap()
        .iter()
        .map(|site_bookmark| BookmarkData::from(site_bookmark))
        .collect::<Vec<_>>();

    let bookmarks_model = Rc::new(VecModel::from(bookmarks.clone()));
    launcher_window.set_bookmarks(bookmarks_model.into());

    launcher_actions.on_close(|| slint::quit_event_loop().unwrap());

    launcher_window.on_splash_image(|| splash_image());

    {
        let launcher_config = Arc::clone(&launcher_config);
        let launcher_window_weak = launcher_window.as_weak();

        launcher_actions.on_create_site(move || {
            let dir_option = FileDialog::new().pick_folder();

            if let Some(dir) = dir_option {
                let launcher_window = launcher_window_weak.unwrap();
                launcher_window.hide().unwrap();

                launcher_config.add_bookmark(&dir);

                let editor_config = Arc::clone(&launcher_config.editor_config);

                open_editor(
                    editor_config,
                    dir
                );
            }
        });
    }

    {
        let launcher_config = Arc::clone(&launcher_config);
        let launcher_window_weak = launcher_window.as_weak();

        launcher_actions.on_locate_site(move || {
            let dir_option = FileDialog::new().pick_folder();

            if let Some(dir) = dir_option {
                let launcher_window = launcher_window_weak.unwrap();
                launcher_window.hide().unwrap();

                launcher_config.add_bookmark(&dir);

                open_editor_or_migrator(
                    &launcher_config,
                    dir
                );
            }
        });
    }

    {
        let launcher_config = Arc::clone(&launcher_config);
        let launcher_window_weak = launcher_window.as_weak();

        launcher_actions.on_open_editor(move |path| {
            let site_dir = PathBuf::from(path.as_str());

            if site_dir.exists() {
                let launcher_window = launcher_window_weak.unwrap();
                launcher_window.hide().unwrap();

                launcher_config.bump_bookmark(&site_dir);

                open_editor_or_migrator(
                    &launcher_config,
                    site_dir
                );
            } else {
                popup::spawn_from_slint_thread("The site directory could not be opened. Maybe you moved it or forgot to connect a drive?");
            }
        });
    }

    launcher_actions.on_open_file_browser({
        move |path| {
            if let Err(err) = opener::open(path.as_str()) {
                let message = format!("Could not open file browser: {err}");
                popup::spawn_from_slint_thread(&message);
            }
        }
    });

    launcher_actions.on_open_url(open_url);

    {
        let launcher_config = Arc::clone(&launcher_config);
        let launcher_window_weak = launcher_window.as_weak();

        launcher_actions.on_remove_bookmark(move |path| {
            let launcher_window = launcher_window_weak.unwrap();

            if let Some(index) = bookmarks
                .iter()
                .position(|bookmark| bookmark.path == path)
            {
                bookmarks.remove(index);
                let bookmarks_model = Rc::new(VecModel::from(bookmarks.clone()));
                launcher_window.set_bookmarks(bookmarks_model.into());
                launcher_config.remove_bookmark(Path::new(path.as_str()));
            }
        });
    }

    launcher_window.show().unwrap();

    if let Err(err) = slint::run_event_loop_until_quit() {
        eprintln!("Faircamp could not be started because the Slint event loop could not be initialized.\n\nError details:\n{err}");
    }
}
