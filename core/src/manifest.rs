// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use enolib::prelude::*;
use enolib::{Attribute, Item};

const MAX_SYNOPSIS_CHARS: usize = 256;

mod artist;
mod catalog;
mod catalog_group;
mod release;
mod release_group;
mod track;

pub use artist::read_artist_manifest;
pub use catalog::read_catalog_manifest;
pub use catalog_group::read_catalog_group_manifest;
pub use release::read_release_manifest;
pub use release_group::read_release_group_manifest;
pub use track::read_track_manifest;

fn attribute_error_with_snippet(
    attribute: &Attribute,
    manifest_path: &Path,
    error: &str
) -> String {
    let snippet = attribute.snippet();
    format!("Error in {}:{}:\n\n{}\n\n{}", manifest_path.display(), attribute.line_number, snippet, error)
}

fn element_error_with_snippet(
    element: &Box<dyn SectionElement>,
    manifest_path: &Path,
    error: &str
) -> String {
    let snippet = element.snippet();
    format!("Error in {}:{}:\n\n{}\n\n{}", manifest_path.display(), element.line_number(), snippet, error)
}

fn item_error_with_snippet(
    item: &Item,
    manifest_path: &Path,
    error: &str
) -> String {
    let snippet = item.snippet();
    format!("Error in {}:{}:\n\n{}\n\n{}", manifest_path.display(), item.line_number, snippet, error)
}

fn not_supported_error(
    manifest_name: &str,
    option_key: &str,
    supported_options: &[&str]
) -> String {
    let r_supported_options = supported_options.join(", ");

    format!("This '{option_key}' option was not recognized (check for typos and that the option is supported inside a(n) {manifest_name} manifest).\n\nInside this manifest ({manifest_name}) the following keys are supported:\n{r_supported_options}")
}

#[cfg(not(target_os = "windows"))]
fn platform_printer() -> Box<enolib::TextPrinter> {
    // TODO: Temporarily hard-coded to text for GUI development/testing - eventually reconsider an elegant
    // dynamically switched way (maybe using generics instead of dynamic dispatch via Box<...>?)
    // Also, we probably should (will need to?) publicly expose the `Printer` trait in enolib so
    // we can more easily pull this off.
    // Box::new(enolib::TerminalPrinter)
    Box::new(enolib::TextPrinter)
}

// TODO: Replace with terminal capability based approach, this is
//       just to temporarily fix the situation in Windows command prompt.
#[cfg(target_os = "windows")]
fn platform_printer() -> Box<enolib::TextPrinter> {
    Box::new(enolib::TextPrinter)
}
