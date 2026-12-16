// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Build any faircamp target (core, docs, etc.) with the environment variable
//! FAIRCAMP_VERSION set to override the version that is displayed and reported
//! in resulting builds.
//!
//! For instance to build the docs for version "3.0.0~pre1":
//! "FAIRCAMP_VERSION=3.0.0~pre1 cargo run --bin faircamp-docs -- [output_path]"

/// The link https://faircamp.org/changes/[major.minor.patch]/ for
/// regular tag-based releases. If the version is being overridden using
/// FAIRCAMP_VERSION, it falls back to the more generic release notes index
/// page (https://faircamp.org/changes/).
pub const CHANGES_URL: &str = env!("FAIRCAMP_CHANGES_URL");

/// 7-digit short commit hash or "unknown revision"
pub const REVISION: &str = env!("FAIRCAMP_REVISION");

/// Adaptive version, e.g. "0.23" or "0.23.1" (leaves out patch for major/minor releases)
pub const VERSION_ADAPTIVE_PATCH: &str = env!("FAIRCAMP_VERSION_ADAPTIVE_PATCH");

/// E.g. Full version, "0.23.0" or "1.6.3"
pub const VERSION_WITH_PATCH: &str = env!("FAIRCAMP_VERSION_WITH_PATCH");

/// E.g. "1.2.3 (fairmixes 0abcdef)": the Faircamp version this fork is based on, and the fork's
/// own revision (the generator tags in built sites say this).
pub const VERSION_WITH_PATCH_AND_REVISION: &str = concat!(
    env!("FAIRCAMP_VERSION_WITH_PATCH"),
    " (fairmixes ",
    env!("FAIRCAMP_REVISION"),
    ")"
);

/// Only the major and minor version, e.g. "0.23" or "1.6"
pub const VERSION_WITHOUT_PATCH: &str = env!("FAIRCAMP_VERSION_WITHOUT_PATCH");
