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
mod fold;
mod from_editor;
mod gui_context;
mod launcher;
mod model;
mod open_new_site;
mod open_url;
mod persist;
mod popup;
mod preprocess;
mod reporter;
mod site_tree;
mod to_form_string;
mod update;
mod view;
mod watcher;

use build::build;
use from_editor::FromEditor;
use gui_context::GuiContext;
use model::{IdBuilder, IdBuilderWithContext};
use open_new_site::open_new_site;
use open_url::open_url;
use popup::spawn_popup;
use preprocess::preprocess;
use reporter::GuiReporter;
use site_tree::site_tree;
use to_form_string::{ToEditorVecString, ToFormString};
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
