// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use clap::ArgMatches;

use faircamp_core::debug_site;

use crate::get_site;

pub fn handle_debug(debug_matches: &ArgMatches) -> Result<(), ()> {
    let (_cache, context, _processing, site) = get_site(debug_matches)?;

    debug_site(&context, &site);

    Ok(())
}
