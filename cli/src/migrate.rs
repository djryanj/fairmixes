// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use anstream::eprintln;
use clap::ArgMatches;

use crate::get_site_dir_implicit;
use crate::style::{GREEN, RED};

pub fn handle_migrate(migrate_matches: &ArgMatches) -> Result<(), ()> {
    let site_dir = get_site_dir_implicit(migrate_matches)?;

    match faircamp_migrate::migrate_v1_to_v2(&site_dir) {
        Ok(migration) => {
            let report = &migration.report;
            let report_path_display = migration.report_path.display();
            let v2_site_dir_display = migration.site_dir.display();

            eprintln!("{GREEN}Migration complete{GREEN:#}");
            eprintln!("Your site has been migrated to {v2_site_dir_display}");
            eprintln!("Here is the migration report:");
            eprintln!("\n{report}\n");
            eprintln!("This migration report was also written to {report_path_display}");

            Ok(())
        }
        Err(err) => {
            eprintln!("{RED}Migration failed due to a file error{RED:#}\n{err}");

            Err(())
        }
    }
}
