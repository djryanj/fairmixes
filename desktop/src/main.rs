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
mod editor_config;
mod editor_serde;
mod fold;
mod from_editor;
mod from_editor_extended;
mod gui_context;
mod gui_reporter;
mod launcher;
mod launcher_config;
mod mappings;
mod migrator;
mod model;
mod navigation;
mod open_editor;
mod open_url;
mod persist;
mod popup;
mod preprocess;
mod preview;
mod site_bookmark;
mod splash_image;
mod to_editor;
mod update;
mod validation;
mod view;
mod watcher;

use editor_config::EditorConfig;
use from_editor::FromEditor;
use from_editor_extended::FromEditorExtended;
use gui_context::{GuiContext, LastBuild};
use gui_reporter::{GuiReporterReceiver, GuiReporterSender};
use gui_reporter::gui_reporter;
use launcher_config::LauncherConfig;
use migrator::open_migrator;
use model::{IdBuilder, IdBuilderWithContext};
use navigation::navigation_data;
use open_editor::open_editor;
use open_url::open_url;
use preview::preview;
use site_bookmark::SiteBookmark;
use splash_image::splash_image;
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
