// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use chrono::{DateTime, NaiveDate};
use slint::{
    ComponentHandle,
    Model,
    SharedString
};
use url::Url;

use faircamp_core::{
    FilesystemSafeString,
    Permalink,
    PodcastCategory,
    Price,
    SiteMetadata,
    Synopsis
};

use crate::{
    GuiContext,
    EditorWindow,
    Validation
};

pub fn bind(
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext>
) {
    let validation = editor_window.global::<Validation>();

	// Bind all validation related callbacks

    let gui_context_clone = Arc::clone(&gui_context);

    validation.on_validate_assets(move |items| {
        items
            .iter()
            .find_map(|item| {
                let user_path = item.trim();

                if !user_path.is_empty() &&
                    !gui_context_clone.context.site_dir.join(user_path).exists()
                {
                    Some(user_path.into())
                } else {
                    None
                }
            })
            .unwrap_or(SharedString::new())
    });

    validation.on_validate_date(move |value| {
        match NaiveDate::parse_from_str(&value, "%Y-%m-%d") {
            Ok(_) => SharedString::new(),
            Err(err) => SharedString::from(err.to_string())
        }
    });

    validation.on_validate_datetime(move |value| {
        match DateTime::parse_from_rfc3339(&value) {
            Ok(_) => SharedString::new(),
            Err(err) => SharedString::from(err.to_string())
        }
    });

    validation.on_validate_download_codes(move |value| {
        value
            .chars()
            .all(|c: char|
                c.is_ascii_alphanumeric() ||
                c == '-' ||
                c == '_' ||
                c == '\n' ||
                c == '\r'
            )
    });

    validation.on_validate_download_links(move |attributes| {
        attributes
            .iter()
            .all(|attribute| {
                let label = attribute.key.trim();
                let target = attribute.value.trim();

                (label.is_empty() && target.is_empty()) ||
                (
                    !target.is_empty() &&
                    !target.contains(char::is_whitespace) &&
                    Url::parse(target).is_ok()
                )
            })
    });

    validation.on_validate_filesystem_safe_string(move |string| {
        match FilesystemSafeString::validate(string.as_str()) {
            Ok(()) => SharedString::new(),
            Err(valid_suggestion) => SharedString::from(valid_suggestion)
        }
    });

    validation.on_validate_links(move |attributes| {
        attributes
            .iter()
            .all(|attribute| {
                let label = attribute.key.trim();
                let target = attribute.value.trim();

                (label.is_empty() && target.is_empty()) ||
                (
                    !target.is_empty() &&
                    !target.contains(char::is_whitespace) &&
                    (target.starts_with('#') || Url::parse(target).is_ok())
                )
            })
    });

    validation.on_validate_number(move |input| {
        input.parse::<u32>().is_ok()
    });

    validation.on_validate_permalink(move |permalink| {
        // TODO: Cross-validation against all other permalinks?! (Will require
        // more complex error return semantics, potentially using a struct?)
        // Also: This is currently a pure callback (context does not matter),
        // but as soon as we validate against the entire site it becomes
        // somewhat impure .. consider possible implications
        match Permalink::validate(permalink.as_str()) {
            Ok(()) => SharedString::new(),
            Err(valid_suggestion) => SharedString::from(valid_suggestion)
        }
    });

    validation.on_validate_podcast_categories(move |value| {
        value
            .lines()
            .all(|line| {
                let line_trimmed = line.trim();

                if line_trimmed.is_empty() {
                    true
                } else {
                    PodcastCategory::try_from(line_trimmed).is_ok()
                }
            })
    });

    validation.on_validate_price(move |price| {
        match Price::try_from(price.as_str()) {
            Ok(_) => SharedString::new(),
            Err(err) => SharedString::from(err.to_string())
        }
    });

    validation.on_validate_site_metadata(move |value| {
        SiteMetadata::parse(&value)
            .err()
            .as_deref()
            .unwrap_or("")
            .into()
    });

    validation.on_validate_synopsis(move |synopsis| {
        match Synopsis::try_from(synopsis.as_str()) {
            Ok(_) => 0,
            Err(chars_count) => chars_count as i32
        }
    });

    validation.on_validate_url(move |url| {
        match Url::parse(url.as_str()) {
            Ok(_) => SharedString::new(),
            Err(err) => SharedString::from(err.to_string())
        }
    });

    // Set validation related properties

    validation.set_max_synopsis_chars(Synopsis::MAX_CHARS as i32);
}
