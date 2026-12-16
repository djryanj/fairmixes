// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::net::IpAddr;
use std::path::PathBuf;

use clap::{
    Arg,
    ArgAction,
    ArgGroup,
    Command
};
use clap::value_parser;
use indoc::indoc;

use faircamp_version::{REVISION, VERSION_WITH_PATCH};

#[derive(Clone, Copy)]
pub enum Edition {
    CommandLine,
    Desktop
}

/// Uses clap to build the main commmand for the faircamp command line and
/// returns it.
pub fn build(edition: Edition) -> Command {
    let about;
    let after_help_text;
    let arg_required_else_help;
    let version;

    let features = env!("FAIRCAMP_FEATURES");

    match edition {
        Edition::CommandLine => {
            about = "A static site generator for audio producers (Command line edition)";
            after_help_text = None;
            arg_required_else_help = true;
            version = format!("{REVISION}, based on Faircamp {VERSION_WITH_PATCH} (Command line edition, {features})");
        }
        Edition::Desktop => {
            about = "A static site generator for audio producers (Desktop edition)";
            after_help_text = Some("To start the graphical editor pass no arguments at all");
            arg_required_else_help = false;
            version = format!("{REVISION}, based on Faircamp {VERSION_WITH_PATCH} (Desktop edition, {features})");
        }
    }

    let build_dir = Arg::new("build-dir")
        .help("Override build directory (default: <site-dir>/.faircamp_build/)")
        .long("build-dir")
        .value_parser(value_parser!(PathBuf));

    let cache_dir = Arg::new("cache-dir")
        .help("Override cache directory (default: <site-dir>/.faircamp_cache/)")
        .long("cache-dir")
        .value_parser(value_parser!(PathBuf));

    let debug_translations = Arg::new("debug-translations")
        .action(ArgAction::SetTrue)
        .help(r#"Replace translated strings with their keys (e.g. "copy_link" instead of "Copy Link")"#)
        .long("debug-translations");

    let deploy = Arg::new("deploy")
        .action(ArgAction::SetTrue)
        .conflicts_with("preview")
        .help("Deploy to a server via rsync. Specify the destination with --deploy-destination. (The full command is: `rsync -avz --delete [your_build_dir/] [deploy_destination]`)")
        .long("deploy");

    let deploy_destination = Arg::new("deploy-destination")
        .help(r#"Configure the deploy destination (passed to rsync as [DEST] argument), e.g. "user@example.com:/var/www/example.com/music/""#)
        .long("deploy-destination")
        .requires("deploy");

    let force_server = Arg::new("force-server")
        .action(ArgAction::SetTrue)
        .help(r#"Always use a local server to preview (otherwise automatically decided)"#)
        .long("force-server");

    let ignore_errors = Arg::new("ignore-errors")
        .action(ArgAction::SetTrue)
        .help(indoc!("
            By default, a build is interrupted when there are errors (e.g. invalid
            manifest options). With this option the build continues anyway when
            there are errors. Note that some critical errors can not be ignored
            (permalink conflicts, notably).
        "))
        .long("ignore-errors");

    let ip = Arg::new("ip")
        .help("Set the ip used by the preview server (default: 127.0.0.1)")
        .long("ip")
        .value_parser(value_parser!(IpAddr));

    let no_clean_urls = Arg::new("no-clean-urls")
        .action(ArgAction::SetTrue)
        .help(r#"Generate full links, e.g. "/my-album/index.html" instead of "/my-album/". Creates a build that is fully browsable from your local disk without a webserver"#)
        .long("no-clean-urls");

    let non_interactive = Arg::new("non-interactive")
        .action(ArgAction::SetTrue)
        .help(r#"Disable interactive command line prompts (e.g. delete confirmations)."#)
        .long("non-interactive");

    let port = Arg::new("port")
        .help("Set the port used by the preview server (default: 3247 or another available one in the range 3247-3263 or 8080-8096)")
        .long("port")
        .value_parser(value_parser!(u16));

    let preview_arg = Arg::new("preview")
        .action(ArgAction::SetTrue)
        .conflicts_with("deploy")
        .help("Preview site in the browser after rendering")
        .long("preview");

    let run_anyway = Arg::new("run-anyway")
        .action(ArgAction::SetTrue)
        .help("Disables the migration prompt when trying to process a v1 site directory")
        .hide(true)
        .long("run-anyway");

    let site_dir = Arg::new("site-dir")
        .help("Override the site directory (default: current directory)")
        .long("site-dir")
        .value_parser(value_parser!(PathBuf));

    let theming_widget = Arg::new("theming-widget")
        .action(ArgAction::SetTrue)
        .help("Injects a small widget into the page which allows you to interactively explore different theme color configurations")
        .long("theming-widget");

    let build = Command::new("build")
        .about("Build a site")
        .arg(&build_dir)
        .arg(&cache_dir)
        .arg(&debug_translations)
        .arg(&deploy)
        .arg(&deploy_destination)
        .arg(&force_server)
        .arg(&ignore_errors)
        .arg(&ip)
        .arg(&no_clean_urls)
        .arg(&non_interactive)
        .arg(&port)
        .arg(&preview_arg)
        .arg(&run_anyway)
        .arg(&site_dir)
        .arg(&theming_widget);

    let cache = {
        let analyze = Command::new("analyze")
            .about("Report cached assets that were not used in the last build, including consumed disk space")
            .arg(&cache_dir)
            .arg(&run_anyway)
            .arg(&site_dir);

        let optimize = Command::new("optimize")
            .about("Reclaim disk space by removing cached assets that were not used in the last build")
            .arg(&cache_dir)
            .arg(&run_anyway)
            .arg(&site_dir);

        Command::new("cache")
            .about("Manage cached assets")
            .arg_required_else_help(true)
            .subcommand(analyze)
            .subcommand(optimize)
            .subcommand_required(true)
    };

    let clean = {
        let build_dir_args = ArgGroup::new("build-dir-args")
            .args(["build-dir", "site-dir"]);

        let cache_dir_args = ArgGroup::new("cache-dir-args")
            .args(["cache-dir", "site-dir"]);

        let build = Command::new("build")
            .subcommand_negates_reqs(true)
            .about("Delete the build directory")
            .arg(&build_dir)
            .arg(&non_interactive)
            .arg(&site_dir)
            .group(build_dir_args);

        let cache = Command::new("cache")
            .about("Delete the cache directory")
            .arg(&cache_dir)
            .arg(&non_interactive)
            .arg(&site_dir)
            .group(cache_dir_args);

        Command::new("clean")
            .about("Delete directories created by faircamp")
            .arg(&build_dir)
            .arg(&cache_dir)
            .arg(&non_interactive)
            .arg(&site_dir)
            .args_conflicts_with_subcommands(true)
            .subcommand(build)
            .subcommand(cache)
    };

    let debug = {
        Command::new("debug")
            .about("Print debug information")
            .arg(&build_dir)
            .arg(&cache_dir)
            .arg(&run_anyway)
            .arg(&site_dir)
    };

    let docs = {
        let version = Arg::new("previous-version")
            .help("Open docs for a specific version (available: '1.7', '2.0')");

        Command::new("docs")
           .about("Open docs in the browser")
           .arg(version)
    };

    let migrate = Command::new("migrate")
        .about("Migrate a site directory from v1 to v2")
        .arg(&site_dir);

    let preview_command = Command::new("preview")
        .about("Build and preview a site in the browser")
        .arg(&build_dir)
        .arg(&cache_dir)
        .arg(&debug_translations)
        .arg(&force_server)
        .arg(&ignore_errors)
        .arg(&ip)
        .arg(&no_clean_urls)
        .arg(&non_interactive)
        .arg(&port)
        .arg(&run_anyway)
        .arg(&site_dir)
        .arg(&theming_widget);

    let tree = {
        let tree_file = Arg::new("tree-file")
            .help(r#"JSON file"#)
            .required(true)
            .value_parser(value_parser!(PathBuf));

        let export = Command::new("export")
            .about(r#"Build, precompute and export the site tree of the faircamp site to the specified JSON file"#)
            .arg(&build_dir)
            .arg(&cache_dir)
            .arg(&ignore_errors)
            .arg(&non_interactive)
            .arg(&run_anyway)
            .arg(&site_dir)
            .arg(&tree_file);

        let render = Command::new("render")
            .about(r#"Render a faircamp site based on the provided site tree in the specified JSON file (this bypasses the site directory as input entirely)"#)
            .arg(&build_dir)
            .arg(&debug_translations)
            .arg(&deploy)
            .arg(&deploy_destination)
            .arg(&force_server)
            .arg(&ip)
            .arg(&no_clean_urls)
            .arg(&non_interactive)
            .arg(&port)
            .arg(&preview_arg)
            .arg(&site_dir)
            .arg(&theming_widget)
            .arg(&tree_file);

        Command::new("tree")
            .about("Experimental: Export or render a site tree")
            .arg_required_else_help(true)
            .subcommand(export)
            .subcommand(render)
            .subcommand_required(true)
    };

    let mut faircamp = Command::new("fairmixes")
        .about(about)
        .arg_required_else_help(arg_required_else_help)
        .after_help("All commands that access the site directory will assume the current directory to be the site directory to operate on. Specify --site-dir <site-dir> to operate on a different directory than the current one.")
        .subcommand(build)
        .subcommand(cache)
        .subcommand(clean)
        .subcommand(docs)
        .subcommand(debug)
        .subcommand(migrate)
        .subcommand(preview_command)
        .subcommand(tree)
        .version(version);

    if let Some(after_help_text) = after_help_text {
        faircamp = faircamp.after_help(after_help_text);
    }

    faircamp
}
