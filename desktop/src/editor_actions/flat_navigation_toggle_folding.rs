// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::{ComponentHandle, Model};

use crate::{
    EditorActions,
    EditorState,
    EditorWindow,
    Folding
};

pub fn bind_flat_navigation_toggle_folding(editor_window: &EditorWindow) {
    let editor_actions = editor_window.global::<EditorActions>();
    let editor_window_weak = editor_window.as_weak();

    editor_actions.on_flat_navigation_toggle_folding(move |source_path_shared| {
        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        let navigation_data = editor_state.get_navigation();

        let mut filter_releases = None;

        // Fold release list directories
        for (row_index, flat_item) in navigation_data.releases.iter().enumerate() {
            // Subsequent folding/hiding of items that are children of the
            // item whose folding we initially changed
            if let Some((filter, filter_depth)) = &filter_releases {
                if flat_item.depth < *filter_depth {
                    // We hit a sibling (or a parent's sibling) of the element
                    // we folded/unfolded, meaning we can exit early
                    break;
                } else if flat_item.depth == *filter_depth {
                    let mut flat_item_cloned = flat_item.clone();

                    if *filter {
                        flat_item_cloned.filtered = true;
                        flat_item_cloned.folding.fold();
                    } else {
                        flat_item_cloned.filtered = false;
                    }

                    navigation_data.releases.set_row_data(row_index, flat_item_cloned);
                } else /* if flat_item.depth > *filter_depth */ {
                    if *filter {
                        let mut flat_item_cloned = flat_item.clone();
                        flat_item_cloned.filtered = true;
                        flat_item_cloned.folding.fold();
                        navigation_data.releases.set_row_data(row_index, flat_item_cloned);
                    }
                }
            }

            // Primary folding of the item which was requested to be (un-)folded
            if flat_item.folding != Folding::Unfoldable {
                if flat_item.source_path == source_path_shared {
                    let mut flat_item_cloned = flat_item.clone();

                    flat_item_cloned.folding.toggle();

                    filter_releases = Some((
                        flat_item_cloned.folding.folded(),
                        flat_item_cloned.depth + 1
                    ));

                    navigation_data.releases.set_row_data(row_index, flat_item_cloned);
                }
            }
        }
    });
}
