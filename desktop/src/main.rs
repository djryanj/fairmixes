// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

// Prevent console window in addition to Slint window in Windows release
// builds when, e.g., starting the app via file manager. Ignored on other
// platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod build;
mod create_artist;
mod create_catalog;
mod editor_state;
mod fold;
mod from_editor;
mod gui_context;
mod launcher;
mod launcher_state;
mod model;
mod navigation;
mod open_editor;
mod open_url;
mod persist;
mod popup;
mod preprocess;
mod reporter;
mod site_bookmark;
mod to_editor;
mod update;
mod validation;
mod view;
mod watcher;

use build::build;
use editor_state::EditorState;
use from_editor::{FromEditor, FromEditorExtended};
use gui_context::GuiContext;
use launcher_state::LauncherState;
use model::{IdBuilder, IdBuilderWithContext};
use navigation::navigation_data;
use open_editor::open_editor;
use open_url::open_url;
use popup::spawn_popup;
use preprocess::preprocess;
use reporter::GuiReporter;
use site_bookmark::SiteBookmark;
use to_editor::{ToEditor, ToEditorVecString};
use watcher::WatcherBypass;
use watcher::watch;
use update::update;

use std::process::ExitCode;

slint::include_modules!();

fn main() -> ExitCode {
    // If any commandline arguments are passed, faircamp runs in
    // cli mode, returning an exit code after completion.
    if let Some(exit_code) = faircamp_cli_lib::handle_desktop() {
        return exit_code;
    }

    // If no commandline arguments were passed, faircamp starts
    // in graphical desktop application mode.
    launcher::run();

    ExitCode::SUCCESS
}
