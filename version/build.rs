// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::env;
use std::process::Command;

const CHANGES_INDEX_URL: &str = "https://faircamp.org/changes/";

/// fairmixes: the container build has neither a .git directory nor git, so CI passes the commit
/// in FAIRMIXES_REVISION (shortened to 7 characters, like the git output below).
///
/// Call git to determine the 7-digit short hash of the current revision.
/// If git is not available, we fall back to "unknown revision".
/// The output is stored in FAIRCAMP_REVISION.
fn compute_revision() {
    println!("cargo:rerun-if-env-changed=FAIRMIXES_REVISION");

    let mut git = Command::new("git");

    git.args(["rev-parse", "--short", "HEAD"]);

    let revision = if let Ok(revision) = env::var("FAIRMIXES_REVISION") {
        revision.chars().take(7).collect()
    } else if let Ok(output) = git.output() && output.status.success() {
        // We trim this because the output includes a trailing newline
        String::from_utf8(output.stdout).unwrap().trim().into()
    } else {
        String::from("unknown revision")
    };

    println!("cargo:rustc-env=FAIRCAMP_REVISION={revision}");
}

/// Provides three variables to the consecutive build step:
/// - FAIRCAMP_VERSION_ADAPTIVE_PATCH (With patch only if it is a patch release, e.g. "1.2.1")
/// - FAIRCAMP_VERSION_WITH_PATCH (Always with patch, e.g. "1.2.0")
/// - FAIRCAMP_VERSION_WITHOUT_PATCH (Always without patch, e.g. "1.2")
///
/// If FAIRCAMP_VERSION is used to override the version, all three variables
/// will contain the full version, e.g. "2.0.0~pre1".
fn compute_version() {
    let changes_url;
    let version_adaptive_patch;
    let version_with_patch;
    let version_without_patch;

    if let Ok(override_version) = env::var("FAIRCAMP_VERSION") {
        // An override version can be somewhat arbitrary, or refer to a
        // version for which there are no release notes available online yet,
        // so here we always fall back to the more general release notes
        // index page to avoid linking to a potentially unavailable page.
        changes_url = CHANGES_INDEX_URL.to_string();

        version_adaptive_patch = override_version.clone();
        version_with_patch = override_version.clone();
        version_without_patch = override_version;
    } else {
        // For regular tag-based releases our convention currently is that
        // there is always a dedicated release notes page available for the
        // given tag at the major.minor.patch/ directory under the release
        // notes index page.
        changes_url = format!("{CHANGES_INDEX_URL}{}/", env!("CARGO_PKG_VERSION"));

        version_adaptive_patch = if env!("CARGO_PKG_VERSION_PATCH") == "0" {
            concat!(
                env!("CARGO_PKG_VERSION_MAJOR"),
                '.',
                env!("CARGO_PKG_VERSION_MINOR")
            ).to_string()
        } else {
            env!("CARGO_PKG_VERSION").to_string()
        };

        version_with_patch = env!("CARGO_PKG_VERSION").to_string();

        version_without_patch = concat!(
            env!("CARGO_PKG_VERSION_MAJOR"),
            '.',
            env!("CARGO_PKG_VERSION_MINOR")
        ).to_string();
    }

    println!("cargo:rerun-if-env-changed=FAIRCAMP_VERSION");
    println!("cargo:rustc-env=FAIRCAMP_CHANGES_URL={changes_url}");
    println!("cargo:rustc-env=FAIRCAMP_VERSION_ADAPTIVE_PATCH={version_adaptive_patch}");
    println!("cargo:rustc-env=FAIRCAMP_VERSION_WITH_PATCH={version_with_patch}");
    println!("cargo:rustc-env=FAIRCAMP_VERSION_WITHOUT_PATCH={version_without_patch}");
}

fn main() {
    compute_revision();
    compute_version();
}
