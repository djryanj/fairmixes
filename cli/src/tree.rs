// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::PathBuf;

use anstream::eprintln;
use chrono::Utc;
use clap::ArgMatches;

use faircamp_core::ProcSite;

use crate::{
    get_site_dir_explicit,
    perform_deploy,
    perform_preview,
    preprocess_site
};
use crate::prompt;
use crate::style::BRIGHT_YELLOW;

pub fn handle_tree(tree_matches: &ArgMatches) -> Result<(), ()> {
    match tree_matches.subcommand() {
        Some(("export", export_matches)) => handle_export(export_matches),
        Some(("render", render_matches)) => handle_render(render_matches),
        _ => unreachable!()
    }
}

fn handle_export(export_matches: &ArgMatches) -> Result<(), ()> {
    let invocation_time = Utc::now();

    let (
        _cache,
        _context,
        proc_site,
        _processing,
        _site
    ) = preprocess_site(invocation_time, export_matches)?;

    let tree_file = export_matches.get_one::<PathBuf>("tree-file").unwrap();

    let json = serde_json::to_string_pretty(&proc_site).unwrap();
    fs::write(&tree_file, json).unwrap();

    Ok(())
}

fn handle_render(render_matches: &ArgMatches) -> Result<(), ()> {
    let invocation_time = Utc::now();

    let build_dir = if let Some(path) = render_matches.get_one::<PathBuf>("build-dir") {
        path.to_path_buf()
    } else {
        get_site_dir_explicit(render_matches)?.join(".faircamp_build")
    };

    let tree_file = render_matches.get_one::<PathBuf>("tree-file").unwrap();

    let json = match fs::read_to_string(&tree_file) {
        Ok(json) => json,
        Err(err) => {
            let tree_file_display = tree_file.display();
            eprintln!("The JSON site tree file {tree_file_display} could not be opened, did you specify the correct filename/path? ({err})");
            return Err(());
        }
    };

    let mut proc_site: ProcSite = match serde_json::from_str(&json) {
        Ok(proc_site) => proc_site,
        Err(err) => {
            eprintln!("The JSON site tree file could not be deserialized:\n{err}");
            return Err(());
        }
    };

    let debug_translations = render_matches.get_flag("debug-translations");
    let theming_widget = render_matches.get_flag("theming-widget");

    if render_matches.get_flag("no-clean-urls") {
        proc_site.clean_urls = false;
    }

    // Rendering itself can fail when the filenames of user assets collide
    // with assets used by faircamp.
    if let Err(err) = faircamp_renderer::render(
        &build_dir,
        debug_translations,
        invocation_time,
        &proc_site,
        theming_widget
    ) {
        eprintln!("{err}");
        return Err(());
    }

    if render_matches.get_flag("deploy") {
        if render_matches.get_flag("theming-widget") {
            if render_matches.get_flag("non-interactive") {
                eprint!("{BRIGHT_YELLOW}Heads up: You are deploying a site with the theming widget enabled, continue? [Y/n]{BRIGHT_YELLOW:#} ");

                if !prompt::confirm_y_n()? {
                    eprintln!("Aborted as requested");
                    return Err(());
                }
            } else {
                eprintln!("{BRIGHT_YELLOW}Heads up: The site is being deployed with the theming widget enabled.{BRIGHT_YELLOW:#} ");
            }
        }

        perform_deploy(&build_dir, render_matches)?;
    } else if render_matches.get_flag("preview") {
        perform_preview(
            &build_dir,
            render_matches,
            &proc_site
        )?;
    }

    // TODO: Preview etc. is missing here for now, add eventually.

    Ok(())
}
