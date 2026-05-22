// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::net::IpAddr;
use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command};
use clap::value_parser;
use indoc::indoc;

use faircamp_version::VERSION_WITH_PATCH_AND_REVISION;

pub enum Edition {
    CommandLine,
    Desktop
}

pub fn parse(edition: Edition) -> ArgMatches {
    let about;
    let after_help_text;
    let site_dir_required;
    let version;

    let features = env!("FAIRCAMP_FEATURES");

    match edition {
        Edition::CommandLine => {
            about = "A static site generator for audio producers (Command line edition)";
            after_help_text = None;
            site_dir_required = true;
            version = format!("{VERSION_WITH_PATCH_AND_REVISION} (Command line edition, {features})");
        }
        Edition::Desktop => {
            about = "A static site generator for audio producers (Desktop edition)";
            after_help_text = Some("To start the graphical editor pass no arguments at all");
            site_dir_required = false;
            version = format!("{VERSION_WITH_PATCH_AND_REVISION} (Desktop edition, {features})");
        }
    }

    let analyze_cache = Arg::new("analyze-cache")
        .action(ArgAction::SetTrue)
        .help("Reports cached assets that currently appear obsolete and their consumed disk space (no build is performed)")
        .long("analyze-cache");

    let build_dir = Arg::new("build-dir")
        .help("Override build directory (default is .faircamp_build/ inside the site directory)")
        .long("build-dir")
        .value_parser(value_parser!(PathBuf));

    let cache_dir = Arg::new("cache-dir")
        .help("Override cache directory (default is .faircamp_cache/ inside the site directory)")
        .long("cache-dir")
        .value_parser(value_parser!(PathBuf));

    let debug = Arg::new("debug")
        .action(ArgAction::SetTrue)
        .help("Print debug information for the site (no build is performed)")
        .long("debug");

    let debug_translations = Arg::new("debug-translations")
        .action(ArgAction::SetTrue)
        .help("The site is rendered with every translatable interface string showing its key instead of its value (=translation)")
        .long("debug-translations");

    let deploy = Arg::new("deploy")
        .action(ArgAction::SetTrue)
        .help("Deploys to the configured server via rsync after the build is finished. Specify the destination with --deploy-destination. (The full command is: `rsync -avz --delete [your_build_dir/] [deploy_destination]`)")
        .long("deploy")
        .short('d');

    let deploy_destination = Arg::new("deploy-destination")
        .help(r#"Configures the deploy destination (passed to rsync as [DEST] argument), e.g. "user@example.com:/var/www/example.com/music/""#)
        .long("deploy-destination");

    let docs = Arg::new("docs")
        .action(ArgAction::SetTrue)
        .help("Opens the faircamp docs in your browser, does not do anything else.")
        .long("docs");

    let exclude = Arg::new("exclude")
        .help(indoc!("
            Excludes all file paths that contain the specified pattern from being
            processed. Multiple can be supplied. Matching is done by simple
            case-sensitive string comparison - no glob/regex.
        "))
        .long("exclude");

    let export_tree = Arg::new("export-tree")
        .help(r#"Experimental: Build, precompute and export the "data tree" of the faircamp site to the specified JSON file"#)
        .long("export-tree")
        .value_parser(value_parser!(PathBuf));

    let ignore_errors = Arg::new("ignore-errors")
        .action(ArgAction::SetTrue)
        .help(indoc!("
            By default, a build is interrupted when there are errors (e.g. invalid
            manifest options). With this option the build continues anyway when
            there are errors. Note that some critical errors can not be ignored
            (permalink conflicts, notably).
        "))
        .long("ignore-errors");

    let include = Arg::new("include")
        .help(indoc!("
            Pass this so only file paths that contain the specified pattern will
            get processed. Multiple can be supplied. Matching is done by simple
            case-sensitive string comparison - no glob/regex.
        "))
        .long("include");

    let migrate = Arg::new("migrate")
        .action(ArgAction::SetTrue)
        .help("Migrate the site directory from v1 to v2")
        .long("migrate");

    let no_clean_urls = Arg::new("no-clean-urls")
        .action(ArgAction::SetTrue)
        .help(r#"Generate full links, e.g. "/my-album/index.html" instead of "/my-album/". Creates a build that is fully browsable from your local disk without a webserver"#)
        .long("no-clean-urls");

    let optimize_cache = Arg::new("optimize-cache")
        .action(ArgAction::SetTrue)
        .help("Reclaims disk space by removing all cached assets that were not used for the last build and exits (no build is performed)")
        .long("optimize-cache");

    let preview = Arg::new("preview")
        .action(ArgAction::SetTrue)
        .help("Locally previews the build in the browser after the build is finished (usually spins up an http server, except for builds with --no-clean-urls which can be directly browsed)")
        .long("preview")
        .short('p');

    let preview_ip = Arg::new("preview-ip")
        .help("Can be set in conjunction with --preview to manually configure the ip used by the preview server (otherwise faircamp chooses 127.0.0.1 on its own)")
        .long("preview-ip")
        .value_parser(value_parser!(IpAddr));

    let preview_port = Arg::new("preview-port")
        .help("Can be set in conjunction with --preview to manually configure the port used by the preview server (otherwise faircamp chooses an available port on its own)")
        .long("preview-port")
        .value_parser(value_parser!(u16));

    let render_tree = Arg::new("render-tree")
        .help(r#"Experimental: Render a faircamp site based on the provided "data tree" in the specified JSON file (this bypasses the site directory as input entirely) "#)
        .long("render-tree")
        .value_parser(value_parser!(PathBuf));

    let run_anyway = Arg::new("run-anyway")
        .action(ArgAction::SetTrue)
        .help("Disables the migration prompt when trying to process a v1 site directory")
        .hide(true)
        .long("run-anyway");

    let mut site_dir = Arg::new("site-dir")
        .help("Path to the site directory")
        .value_parser(value_parser!(PathBuf));

    if site_dir_required {
        site_dir = site_dir.required_unless_present_any(["docs", "render-tree"]);
    }

    let theming_widget = Arg::new("theming-widget")
        .action(ArgAction::SetTrue)
        .help("Injects a small widget into the page which allows you to interactively explore different theme color configurations")
        .long("theming-widget");

    let verbose = Arg::new("verbose")
        .action(ArgAction::SetTrue)
        .help("Show more messages during build")
        .long("verbose")
        .short('v');

    let wipe_all = Arg::new("wipe-all")
        .action(ArgAction::SetTrue)
        .help("Wipes the build and cache directory and exits (no build is performed)")
        .long("wipe-all");

    let wipe_build = Arg::new("wipe-build")
        .action(ArgAction::SetTrue)
        .help("Wipes the build directory and exits (no build is performed)")
        .long("wipe-build");

    let wipe_cache = Arg::new("wipe-cache")
        .action(ArgAction::SetTrue)
        .help("Wipes the cache directory and exits (no build is performed)")
        .long("wipe-cache");

    let mut command = Command::new("Faircamp")
        .about(about)
        .arg(analyze_cache)
        .arg(build_dir)
        .arg(cache_dir)
        .arg(debug)
        .arg(debug_translations)
        .arg(deploy)
        .arg(deploy_destination)
        .arg(docs)
        .arg(exclude)
        .arg(export_tree)
        .arg(ignore_errors)
        .arg(include)
        .arg(migrate)
        .arg(no_clean_urls)
        .arg(optimize_cache)
        .arg(preview)
        .arg(preview_ip)
        .arg(preview_port)
        .arg(render_tree)
        .arg(run_anyway)
        .arg(site_dir)
        .arg(theming_widget)
        .arg(verbose)
        .arg(wipe_all)
        .arg(wipe_build)
        .arg(wipe_cache)
        .next_line_help(true)
        .version(version);

    if let Some(after_help_text) = after_help_text {
        command = command.after_help(after_help_text);
    }

    command.get_matches()
}
