// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::SharedString;

use crate::{LastBuild, LastBuildData};

impl From<&LastBuild> for LastBuildData {
     fn from(last_build: &LastBuild) -> LastBuildData {
        let duration = last_build.duration;

        let invocation_time = last_build.invocation_time
            .to_rfc3339()
            .into();

        LastBuildData {
            data_available: true,
            duration,
            invocation_time
        }
    }
}

impl LastBuildData {
    pub fn none() -> LastBuildData {
        LastBuildData {
            data_available: false,
            duration: 0.0,
            invocation_time: SharedString::new()
        }
    }
}
