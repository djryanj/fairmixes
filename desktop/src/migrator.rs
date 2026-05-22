// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::sync::Arc;

use indoc::formatdoc;
use slint::{CloseRequestResponse, ComponentHandle};

use crate::{LauncherConfig, MigratorWindow};
use crate::open_editor;
use crate::popup;

pub fn open_migrator(
    launcher_config: Arc<LauncherConfig>,
    site_dir: PathBuf
) {
    let editor_config = Arc::clone(&launcher_config.editor_config);
    let migrator_window = MigratorWindow::new().unwrap();

    {
        let editor_config = Arc::clone(&editor_config);
        let migrator_window_weak = migrator_window.as_weak();
        let site_dir = site_dir.clone();

        migrator_window.on_automatically_migrate(move || {
            let migrator_window = migrator_window_weak.unwrap();

            match faircamp_migrate::migrate_v1_to_v2(&site_dir) {
                Ok(migration) => {
                    let migration_report_display = migration.report.display();

                    launcher_config.add_bookmark(&migration.site_dir);

                    {
                        let editor_config = Arc::clone(&editor_config);
                        let migrator_window_weak = migrator_window.as_weak();
                        let site_dir = migration.site_dir.clone();

                        migrator_window.on_open_migrated_site(move || {
                            let migrator_window = migrator_window_weak.unwrap();

                            migrator_window.hide().unwrap();

                            let editor_config = Arc::clone(&editor_config);
                            let site_dir = site_dir.clone();

                            open_editor(editor_config, site_dir);
                        });
                    }

                    migrator_window.set_migration_report(migration_report_display.to_string().into());
                    migrator_window.set_migrated_site_dir((*migration.site_dir.to_string_lossy()).into());

                    let url = format!("file://{migration_report_display}");

                    if webbrowser::open(&url).is_err() {
                        let message = formatdoc!("
                            Could not automatically open browser for viewing the migration report.
                            You can manually open the address {url} instead.
                        ");

                        popup::spawn_from_slint_thread(message);
                    }
                }
                Err(error) => {
                    let message = formatdoc!("
                        Migration failed due to an io error ({error}).
                        This means that a file or folder inside the original or target site directory could not be read or written to.
                        Ensure that both are readable (and the latter writable), then reopen your (v1) site directory to reattempt the migration.
                    ");

                    popup::spawn_from_slint_thread(message);
                }
            }
        });
    }

    migrator_window.window().on_close_requested(|| {
        slint::quit_event_loop().unwrap();
        CloseRequestResponse::HideWindow
    });

    migrator_window.on_close(|| slint::quit_event_loop().unwrap());

    {
        let migrator_window_weak = migrator_window.as_weak();

        migrator_window.on_open_anyway(move || {
            let migrator_window = migrator_window_weak.unwrap();

            migrator_window.hide().unwrap();

            let editor_config = Arc::clone(&editor_config);
            let site_dir = site_dir.clone();

            open_editor(editor_config, site_dir);
        });
    }

    migrator_window.show().unwrap();
}
