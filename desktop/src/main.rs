// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

mod editor_actions;
mod editor_config;
mod editor_serde;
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
mod preview;
mod site_bookmark;
mod splash_image;
mod to_editor;
mod update;
mod util;
mod validation;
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
use to_editor::ToEditor;
use watcher::WatcherBypass;
use watcher::watch;
use update::update;
use util::{
    supported_audio_files_filter_label,
    supported_image_files_filter_label
};

use std::process::ExitCode;

use faircamp_cli_lib::Edition;

slint::include_modules!();

fn main() -> ExitCode {
    match faircamp_cli_lib::handle(Edition::Desktop) {
        Ok(handled_by_cli) => {
            if !handled_by_cli {
                #[cfg(all(not(debug_assertions), target_os = "windows"))]
                unsafe {
                    // In Windows release builds we hide faircamp's console
                    // window right after startup if the invocation is not
                    // handled by the cli. We specifically don't use the
                    // #![windows_subsystem = "windows"] top-level crate
                    // attribute for this because this in turn unconditionally
                    // breaks cli functionality, e.g. confirmation prompts
                    // block forever (never reading from stdin) or they
                    // finish instantly without blocking, etc.
                    winapi::um::wincon::FreeConsole();
                }

                // If the passed arguments/commands were not handled by the
                // command line interface, faircamp starts in graphical
                // desktop application mode.
                launcher::run();
            }

            ExitCode::SUCCESS
        }
        Err(()) => ExitCode::FAILURE
    }
}
