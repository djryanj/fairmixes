// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::Context;
use crate::rsync;

pub fn deploy(context: &Context, deploy_destination: &Option<String>) {
    if let Some(destination) = &deploy_destination {
        println!("Deployment started");
        rsync::sync(&context.build_dir, destination).unwrap();
        println!("Deployment finished");
    } else {
        eprintln!("No deployment destination specified, provide one with --deploy-destination");
    }
}
