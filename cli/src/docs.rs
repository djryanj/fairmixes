// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use anstream::eprintln;
use clap::ArgMatches;

use crate::style::{BRIGHT_YELLOW, RED};

const DOCS_URL: &str = "https://faircamp.org/docs";

pub fn handle_docs(docs_matches: &ArgMatches) -> Result<(), ()> {
    let url = match docs_matches.get_one::<&str>("version") {
        Some(version) => {
            // TODO: We need to somewhat semantically parse the version and
            // have a single source of truth for which versions are
            // supported (used here and in the help text for the version)
            if *version != "2.0" &&
                *version != "2.0.0" &&
                *version != "1.7" &&
                *version != "1.7.0"
            {
                return Err(())
            }

            eprintln!("{RED}No docs available for version {version}.{RED:#}");

            format!("{DOCS_URL}/{version}")
        }
        None => DOCS_URL.to_string()
    };

    if webbrowser::open(&url).is_ok() {
        Ok(())
    } else {
        eprintln!("{BRIGHT_YELLOW}Could not open browser for displaying the docs, you need to manually open the url {url} yourself.{BRIGHT_YELLOW:#}");

        Err(())
    }
}
