// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use slint::{
	ComponentHandle,
    Model
};

use faircamp_core::Reporter;

use crate::{
    Folding,
    Globals,
    GuiContext,
    SiteWindow
};

impl Folding {
    pub fn fold(&mut self) {
        *self = match self {
            Folding::Folded => Folding::Folded,
            Folding::Unfolded => Folding::Folded,
            Folding::Unfoldable => Folding::Unfoldable
        }
    }

    pub fn folded(&self) -> bool {
        match self {
            Folding::Folded => true,
            Folding::Unfolded => false,
            Folding::Unfoldable => true
        }
    }

    pub fn toggle(&mut self) {
        *self = match self {
            Folding::Folded => Folding::Unfolded,
            Folding::Unfolded => Folding::Folded,
            Folding::Unfoldable => Folding::Unfoldable
        }
    }
}

pub fn bind_flat_navigation_toggle_folded<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    site_window: &SiteWindow
) {
    let site_window_weak = site_window.as_weak();

    site_window.global::<Globals>().on_flat_navigation_toggle_folded(move |source_path_shared| {
        let site_window = site_window_weak.unwrap();

        let site_tree_data = site_window.get_site_tree();

        let mut filter_releases = None;

        // Fold release list directories
        for (row_index, list_item) in site_tree_data.releases.iter().enumerate() {
            if let Some((filter, filter_depth)) = &filter_releases {
                if list_item.depth < *filter_depth {
                    // We hit a sibling (or a parent's sibling) of the element
                    // we folded/unfolded, meaning we can exit early
                    break;
                } else if list_item.depth == *filter_depth {
                    let mut list_item_cloned = list_item.clone();

                    if *filter {
                        list_item_cloned.filtered = true;
                        list_item_cloned.folding.fold();
                    } else {
                        list_item_cloned.filtered = false;
                    }

                    site_tree_data.releases.set_row_data(row_index, list_item_cloned);
                } else /* if list_item.depth > *filter_depth */ {
                    if *filter {
                        let mut list_item_cloned = list_item.clone();
                        list_item_cloned.filtered = true;
                        list_item_cloned.folding.fold();
                        site_tree_data.releases.set_row_data(row_index, list_item_cloned);
                    }
                }
            }

            if list_item.folding != Folding::Unfoldable {
                if list_item.source_path == source_path_shared {
                    let mut list_item_cloned = list_item.clone();

                    list_item_cloned.folding.toggle();

                    filter_releases = Some((
                        list_item_cloned.folding.folded(),
                        list_item_cloned.depth + 1
                    ));

                    site_tree_data.releases.set_row_data(row_index, list_item_cloned);
                }
            }
        }
    });
}


pub fn bind_tree_navigation_toggle_folded<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    site_window: &SiteWindow
) {
    let site_window_weak = site_window.as_weak();

    site_window.global::<Globals>().on_tree_navigation_toggle_folded(move |source_path_shared| {
        let site_window = site_window_weak.unwrap();

        let site_tree_data = site_window.get_site_tree();

        let mut filter_tree_dirs = None;

        for (row_index, list_item) in site_tree_data.dirs.iter().enumerate() {
            if let Some((filter, filter_depth)) = &filter_tree_dirs {
                if list_item.depth < *filter_depth {
                    // We hit a sibling (or a parent's sibling) of the element
                    // we folded/unfolded, meaning we can exit early
                    break;
                } else if list_item.depth == *filter_depth {
                    let mut list_item_cloned = list_item.clone();

                    if *filter {
                        list_item_cloned.filtered = true;
                        list_item_cloned.folding.fold();
                    } else {
                        list_item_cloned.filtered = false;
                    }

                    site_tree_data.dirs.set_row_data(row_index, list_item_cloned);
                } else /* if list_item.depth > *filter_depth */ {
                    if *filter {
                        let mut list_item_cloned = list_item.clone();
                        list_item_cloned.filtered = true;
                        list_item_cloned.folding.fold();
                        site_tree_data.dirs.set_row_data(row_index, list_item_cloned);
                    }
                }
            }

            if list_item.folding != Folding::Unfoldable {
                if list_item.source_path == source_path_shared {
                    let mut list_item_cloned = list_item.clone();

                    list_item_cloned.folding.toggle();

                    filter_tree_dirs = Some((
                        list_item_cloned.folding.folded(),
                        list_item_cloned.depth + 1
                    ));

                    site_tree_data.dirs.set_row_data(row_index, list_item_cloned);
                }
            }
        }
    });
}
