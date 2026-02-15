// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

// Prevent console window in addition to Slint window in Windows release
// builds when, e.g., starting the app via file manager. Ignored on other
// platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod reporter;
mod webview;

use std::error::Error;
use std::rc::Rc;

use rfd::FileDialog;
use slint::VecModel;
use slint::platform::WindowEvent;

slint::include_modules!();

const DONATE_URL: &str = "https://simonrepp.com/faircamp/#donate";
const WEBSITE_URL: &str = "https://simonrepp.com/faircamp";

fn main() -> Result<(), Box<dyn Error>> {
    let launcher_window = LauncherWindow::new()?;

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

    launcher_window.on_close({
        let launcher_window_weak = launcher_window.as_weak();

        move || {
            let launcher_window = launcher_window_weak.unwrap();
            launcher_window.window().dispatch_event(WindowEvent::CloseRequested);
        }
    });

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

    launcher_window.on_visit_donate({
        move || {
            if webbrowser::open(DONATE_URL).is_err() {
                eprintln!("Could not open donate url in browser");
            }
        }
    });

    launcher_window.on_visit_website({
        move || {
            if webbrowser::open(WEBSITE_URL).is_err() {
                eprintln!("Could not open website in browser");
            }
        }
    });

    launcher_window.run()?;

    let _files = FileDialog::new().pick_file();

    webview::webview().unwrap();

    Ok(())
}
