// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::SourcePath;

#[derive(Clone, Debug)]
pub enum Origin {
    Multitrack(SourcePath),
    MultitrackGroup(SourcePath),
    Site,
    SiteGroup(SourcePath)
}
