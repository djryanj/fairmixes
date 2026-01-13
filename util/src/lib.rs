// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

pub fn ensure_empty_dir(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
    fs::create_dir_all(dir).unwrap();
}

/// Takes a number of bytes and adaptively formats them as [n]B, [n]KB, [n]MB or [n]GB
pub fn format_bytes(size: u64) -> String {
    const BYTES_KB: u64 = 1024;
    const BYTES_MB: u64 = 1024 * BYTES_KB;
    const BYTES_GB: u64 = 1024 * BYTES_MB;

    if size >= 512 * BYTES_MB {
        format!("{:.1}GB", size as f64 / BYTES_GB as f64) // e.g. "0.5GB", "1.3GB", "13.8GB"
    } else if size >= 100 * BYTES_MB {
        format!("{}MB", size / BYTES_MB) // e.g. "64MB", "267MB", "510MB"
    } else if size >= 512 * BYTES_KB {
        format!("{:.1}MB", size as f64 / BYTES_MB as f64) // e.g. "0.5MB", "1.3MB", "62.4MB"
    } else if size >= BYTES_KB {
        format!("{}KB", size / BYTES_KB) // e.g. "3KB", "267KB", "510KB"
    } else {
        format!("{}B", size) // e.g. "367B"
    }
}

pub fn generic_hash(hashable: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    hashable.hash(&mut hasher);
    hasher.finish()
}

/// Given e.g. "\"foo\"", it will first turn the input into "&quot;foo&quot;",
/// then into "&amp;quot;foo&amp;quot;". When this is rendered in the browser,
/// the second escaping pass is removed again, i.e. people will see this on
/// the site: "&quot;foo&quot;". Used to render embeddable code snippets.
pub fn html_double_escape_inside_attribute(string: &str) -> String {
    html_escape_inside_attribute(string)
        .replace('&', "&amp;")
}

/// Given e.g. "me&you", it will first turn the input into "me&amp;you", then
/// into "me&amp;amp;you". When this is rendered for rss feed readers, the
/// first layer of escaping enables nesting of html markup inside xml, and
/// the second layer of escaping differentiates html-reserved characters to
/// not be interpreted as html characters (but rather just displayed
/// verbatim). Used to render various rss feed content.
pub fn html_double_escape_outside_attribute(string: &str) -> String {
    html_escape_outside_attribute(string)
        .replace('&', "&amp;")
}

/// Escape e.g. "me&you" so it can be rendered into an attribute,
/// e.g. as <img alt="me&quot;you" src="...">
pub fn html_escape_inside_attribute(string: &str) -> String {
    string.replace('&', "&amp;")
          .replace('<', "&lt;")
          .replace('>', "&gt;")
          .replace('"', "&quot;")
          .replace('\'', "&#39;")
}

/// Escape e.g. "love>hate" so it can be rendered into the page,
/// e.g. as <span>love&gt;hate</span>
pub fn html_escape_outside_attribute(string: &str) -> String {
    string.replace('&', "&amp;")
          .replace('<', "&lt;")
          .replace('>', "&gt;")
}

/// Convert a numerical hash to a more compact base64 string representation
/// that is safe to use in file names and urls.
pub fn url_safe_base64(hash: u64) -> String {
    URL_SAFE_NO_PAD.encode(hash.to_le_bytes())
}

// Hash the passed object and return a compact base64 string representation
// that is safe to use in file names and urls.
pub fn url_safe_hash_base64(hashable: &impl Hash) -> String {
    let mut hasher = DefaultHasher::new();
    hashable.hash(&mut hasher);
    url_safe_base64(hasher.finish())
}
