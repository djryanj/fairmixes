// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use anstream::eprintln;
use chrono::Utc;
use clap::ArgMatches;
use indoc::formatdoc;

use faircamp_core::CacheOptimization;

use crate::get_cache;
use crate::style::RED;

pub fn handle_cache(cache_command: &ArgMatches) -> Result<(), ()> {
    match cache_command.subcommand() {
        Some(("analyze", analyze_matches)) => {
            let (cache, _context, processing) = get_cache(analyze_matches)?;

            cache.report_stale(&processing);
        }
        Some(("optimize", optimize_matches)) => {
            let (mut cache, context, processing) = get_cache(optimize_matches)?;

            let invocation_time = Utc::now();

            match cache.optimize(
                &context.cache_dir,
                invocation_time,
                CacheOptimization::Immediate,
                &processing
            ) {
                Ok(()) => (),
                Err(err) => {
                    let cache_dir = context.cache_dir.display();
                    let message = formatdoc!("
                        Cache optimization failed due to an io error ({err}).
                        This means that a file or folder inside the cache, or even the cache folder itself, could not be deleted or written to.
                        Ensure that the cache directory {cache_dir} is accessible and writeable, then try again.
                    ");
                    eprintln!("{RED}{message}{RED:#}");
                    return Err(());
                }
            }
        }
        _ => ()
    }

    Ok(())
}
