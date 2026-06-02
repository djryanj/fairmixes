// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use faircamp_core::{
    Cache,
    Context,
    ImageReference,
    SiteAsset,
    SourcePath
};

pub trait FromEditorExtended: Sized {
    fn from_editor_extended(
        cache: &Mutex<Cache>,
        context: &Context,
        source_path: &SourcePath,
        string: &str
    ) -> Option<Self>;
}

impl FromEditorExtended for ImageReference {
    fn from_editor_extended(
        cache: &Mutex<Cache>,
        context: &Context,
        source_path: &SourcePath,
        string: &str
    ) -> Option<ImageReference> {
        if string.is_empty() {
            None
        } else {
            let absolute_dir = context.site_dir.join(source_path.filesystem_relative());
            let absolute_path = Path::new(string);

            // We walk upwards from the (manifest) dir to find the first common
            // directory with the image path, and then we build the final user
            // path (which we write to the manifest) by concatenating the path
            // upwards we took (e.g. "../../") with the rest of the path that
            // leads to the image from there.
            for (distance, ancestor) in absolute_dir.ancestors().enumerate() {
                if let Ok(remainder) = absolute_path.strip_prefix(ancestor) {
                    let user_path = Path::new(&"../".repeat(distance)).join(remainder);

                    let source_path = absolute_path
                        .strip_prefix(&context.site_dir)
                        .unwrap()
                        .to_path_buf();

                    let obtained_image = cache
                        .lock()
                        .unwrap()
                        .get_or_create_image_view(context, &source_path);

                    let image_reference = ImageReference::new(
                        obtained_image,
                        user_path.display().to_string()
                    );

                    return Some(image_reference);
                }
            }

            unreachable!();
        }
    }
}

impl FromEditorExtended for Vec<SiteAsset> {
    fn from_editor_extended(
        cache: &Mutex<Cache>,
        context: &Context,
        source_path: &SourcePath,
        string: &str
    ) -> Option<Vec<SiteAsset>> {
        // Technically source_path is always the root path ("") here given
        // that the assets setting only exists on the site itself. We're
        // still implementing this in a generically applicable fashion.
        let absolute_dir = context.site_dir.join(source_path.filesystem_relative());

        let assets = string
            .lines()
            .filter_map(|line| {
                let line_trimmed = line.trim();

                if line_trimmed.is_empty() {
                    None
                } else {
                    let absolute_path = absolute_dir.join(line_trimmed);
                    let user_path = line_trimmed.to_string();

                    // TODO: This is actually fallible and at some point we
                    // should handle that too.
                    let site_asset = SiteAsset::new(absolute_path, user_path);

                    Some(site_asset)
                }
            })
            .collect::<Vec<_>>();

        if assets.is_empty() {
            None
        } else {
            Some(assets)
        }
    }
}
