// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use anstream::{eprint, eprintln};
use chrono::Utc;
use clap::ArgMatches;
use indoc::formatdoc;

use crate::style::{BRIGHT_YELLOW, RED};

use faircamp_core::{Context, ProcSite};
use faircamp_core::sync;

use crate::{
    perform_preview,
    preprocess_site,
    print_stats
};
use crate::prompt;

pub fn handle_build(build_matches: &ArgMatches) -> Result<(), ()> {
    let (context, proc_site) = perform_build(build_matches)?;

    if build_matches.get_flag("deploy") {
        if build_matches.get_flag("theming-widget") {
            if build_matches.get_flag("non-interactive") {
                eprint!("{BRIGHT_YELLOW}Heads up: You are deploying a site with the theming widget enabled, continue? [Y/n]{BRIGHT_YELLOW:#} ");

                if !prompt::confirm_y_n()? {
                    eprintln!("Aborted as requested");
                    return Err(());
                }
            } else {
                eprintln!("{BRIGHT_YELLOW}Heads up: The site is being deployed with the theming widget enabled.{BRIGHT_YELLOW:#} ");
            }
        }

        perform_deploy(&context.build_dir, build_matches)?;
    } else if build_matches.get_flag("preview") {
        perform_preview(
            &context.build_dir,
            build_matches,
            &proc_site
        )?;
    }

    Ok(())
}

pub fn perform_build(matches: &ArgMatches) -> Result<(Context, ProcSite), ()> {
    let invocation_time = Utc::now();

    let (
        cache,
        context,
        mut proc_site,
        processing,
        site
    ) = preprocess_site(invocation_time, matches)?;

    // Allows to force-disable clean urls even if set in the site manifest
    // settings (especially to enable automated, archivable builds)
    if matches.get_flag("no-clean-urls") {
        proc_site.clean_urls = false;
    }

    let debug_translations = matches.get_flag("debug-translations");
    let theming_widget = matches.get_flag("theming-widget");

    if matches.get_flag("no-clean-urls") {
        proc_site.clean_urls = false;
    }

    // Rendering itself can fail when the filenames of user assets collide
    // with assets used by faircamp.
    match faircamp_renderer::render(
        &context.build_dir,
        debug_translations,
        invocation_time,
        &proc_site,
        theming_widget
    ) {
        Ok(stats) => print_stats(invocation_time, stats),
        Err(err) => {
            eprintln!("{err}");
            return Err(());
        }
    }

    if let Err(err) = cache.lock().unwrap().optimize(
        &context.cache_dir,
        invocation_time,
        site.cache_optimization(),
        &processing
    ) {
        let cache_dir = context.cache_dir.display();
        let message = formatdoc!("
            Cache optimization failed due to an io error ({err}).
            This means that a file or folder inside the cache, or even the cache folder itself, could not be deleted or written to.
            Ensure that the cache directory {cache_dir} is accessible and writeable, then try again.

            Note that in spite of this, the build finished successfully. This error only occured in the following cache optimization phase.
        ");
        eprintln!("{message}");
        return Err(());
    }

    Ok((context, proc_site))
}

pub fn perform_deploy(
    build_dir: &Path,
    matches: &ArgMatches
) -> Result<(), ()> {
    match matches.get_one::<String>("deploy-destination") {
        Some(deploy_destination) => {
            if !matches.get_flag("non-interactive") {
                eprint!("{BRIGHT_YELLOW}This will deploy to {deploy_destination}), continue? [Y/n]{BRIGHT_YELLOW:#} ");

                if !prompt::confirm_y_n()? {
                    eprintln!("Aborted as requested");
                    return Err(());
                }
            }

            println!("Deployment started");
            sync(&build_dir, deploy_destination).unwrap();
            println!("Deployment finished");
        }
        None => {
            eprintln!("{RED}No deployment destination specified, provide one with --deploy-destination{RED:#}");
            return Err(());
        }
    }

    Ok(())
}
