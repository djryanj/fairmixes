// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::process::ExitCode;

fn main() -> ExitCode {
    env_logger::Builder::from_default_env().init();

    // Main entry point which begins the cli-only program flow
    faircamp_cli_lib::handle_cli_only()
}
