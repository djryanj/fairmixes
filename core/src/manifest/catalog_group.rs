// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::Path;

use crate::{
    Cache,
    CatalogGroup,
    Context,
    Permalink
};

use super::{
    element_error_with_snippet,
    item_error_with_snippet,
    not_supported_error,
    platform_printer
};

const CATALOG_GROUP_OPTIONS: &[&str] = &[
    "copy_link",
    "cover",
    "download_code",
    "download_codes",
    "embedding",
    "link",
    "more",
    "more_label",
    "payment_info",
    "speed_controls",
    "streaming_quality",
    "synopsis",
    "tags",
    "theme",
    "title",
    "track_artist",
    "track_artists",
    "track_download_access",
    "track_downloads",
    "track_extras",
    "track_price",
    "unlock_info"
];

pub fn read_catalog_group_manifest(
    cache: &mut Cache,
    context: &Context,
    catalog_group: &mut CatalogGroup,
    dir: &Path,
    manifest_path: &Path
) {
    let content = match fs::read_to_string(manifest_path) {
        Ok(content) => content,
        Err(err) => {
            let error = format!("Could not read manifest {} ({})", manifest_path.display(), err);
            catalog_group.manifest_errors.push(error);
            return
        }
    };

    let document = match enolib::parse_with_printer(&content, platform_printer()) {
        Ok(document) => document,
        Err(err) => {
            let error = format!("Syntax error in {}:{} ({})", manifest_path.display(), err.line, err);
            catalog_group.manifest_errors.push(error);
            return
        }
    };

    for element in document.elements() {
        match element.key() {
            "copy_link" => 'copy_link: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match value {
                                "enabled" => {
                                    catalog_group.copy_link.set_outgoing(true);
                                }
                                "disabled" => {
                                    catalog_group.copy_link.set_outgoing(false);
                                }
                                _ => {
                                    let message = "This copy_link setting was not recognized (supported values are 'enabled' and 'disabled')";
                                    let error = element_error_with_snippet(element, manifest_path, message);
                                    catalog_group.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'copy_link;
                    }
                }

                let message = "copy_link needs to be provided as a field with a value, e.g.: 'copy_link: disabled'";
                let error = element_error_with_snippet(element, manifest_path, message);
                catalog_group.manifest_errors.push(error);
            }
            "download_code" => 'download_code: {
                if let Ok(field) = element.as_field() {
                    if let Ok(result) = field.value() {
                        if let Some(value) = result {
                            match Permalink::new(value) {
                                Ok(_) => {
                                    let download_codes = vec![value.to_string()];
                                    catalog_group.download_codes.set_outgoing(download_codes);
                                }
                                Err(err) => {
                                    let message = format!("The download code '{value}' contains non-permitted characters ({err})");
                                    let error = element_error_with_snippet(element, manifest_path, &message);
                                    catalog_group.manifest_errors.push(error);
                                }
                            }
                        }

                        break 'download_code;
                    }
                }

                let message = "download_code needs to be provided as a field with a value, e.g.: 'download_code: enterfriend'\n\nFor multiple download_codes specify the download_codes field:\n\ndownload_codes:\n- enterfriend\n- enteralternative";
                let error = element_error_with_snippet(element, manifest_path, message);
                catalog_group.manifest_errors.push(error);
            }
            "download_codes" => 'download_codes: {
                if let Ok(field) = element.as_field() {
                    if let Ok(items) = field.items() {
                        let download_codes = items
                            .iter()
                            .filter_map(|item| {
                                match item.value() {
                                    Some(value) => {
                                        match Permalink::new(value) {
                                            Ok(_) => Some(value.to_string()),
                                            Err(err) => {
                                                let message = format!("The download code '{value}' contains non-permitted characters ({err})");
                                                let error = item_error_with_snippet(item, manifest_path, &message);
                                                catalog_group.manifest_errors.push(error);
                                                None
                                            }
                                        }
                                    }
                                    None => None
                                }
                            })
                            .collect();

                        catalog_group.download_codes.set_outgoing(download_codes);

                        break 'download_codes;
                    }
                }

                let message = "download_codes needs to be provided as a field with items, e.g.:\n\ndownload_codes:\n- enterfriend\n- enteralternative";
                let error = element_error_with_snippet(element, manifest_path, message);
                catalog_group.manifest_errors.push(error);
            }
            other => {
                let message = not_supported_error("group.eno", other, CATALOG_GROUP_OPTIONS);
                let error = element_error_with_snippet(element, manifest_path, &message);
                catalog_group.manifest_errors.push(error);
            }
        }
    }
}
