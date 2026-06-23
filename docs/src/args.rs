// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command};
use clap::value_parser;

pub fn parse() -> ArgMatches {
    let clean_urls = Arg::new("clean-urls")
        .action(ArgAction::SetTrue)
        .help(r#"Use shorter/prettier internal links, e.g. /topic/ instead of /topic/index.html. Creates a build that requires a web server to be viewed"#)
        .long("clean-urls");

    let docs_out_dir = Arg::new("docs-out-dir")
        .help("Directory path to which to write the docs – WARNING: Take extra care specifying the path, this gets overwritten")
        .required(true)
        .value_parser(value_parser!(PathBuf));

    let latest = Arg::new("latest")
        .action(ArgAction::SetTrue)
        .help(r#"Include the optional "latest" section for deployment to faircamp.org/docs/latest"#)
        .long("latest");

    let command = Command::new("Faircamp Docs")
        .about("Documentation generator for Faircamp")
        .arg(clean_urls)
        .arg(docs_out_dir)
        .arg(latest);

    command.get_matches()
}
