// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use slint::ComponentHandle;

use faircamp_core::{
    GetAny,
    Reporter,
    SourcePath
};

use crate::{
    ActiveView,
    ArtistData,
    CatalogData,
    Globals,
    GuiContext,
    MultitrackData,
    MultitrackGroupData,
    SiteData,
    SiteGroupData,
    TrackData
};
use crate::site_tree;

/// Update all visible state (used after we do an update triggered by a change
/// on the filesystem, where we don't know what has changed as granularly, or
/// respectively, where it would be very costly to implement granular
/// updates)
pub fn update<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>
) {
    let gui_context = Arc::clone(&gui_context);

    let site_window_weak = gui_context.site_window_weak.clone();

    let site = gui_context.site_ref();

    let site_dir = gui_context.context.site_dir.clone();

    let update = move || {
        let site_window = site_window_weak.unwrap();

        let site_tree_data = site_tree(&gui_context.context, &site);

        let active_view = site_window.get_active_view();

        let active_source_path = site_window.global::<Globals>().get_active_source_path();
        let source_path = SourcePath::new(active_source_path.as_str().to_string());

        match active_view {
            ActiveView::Artist => {
                if let Some(GetAny::Artist(artist)) = site.get_any(&source_path) {
                    let artist_data = ArtistData::from(&*artist);
                    site_window.set_artist(artist_data);
                }
            }
            ActiveView::Catalog => {
                if let Some(GetAny::Catalog(catalog)) = site.get_any(&source_path) {
                    let catalog_data = CatalogData::from(&*catalog);
                    site_window.set_catalog(catalog_data);
                }
            }
            ActiveView::InvalidDir => {
                // TODO: Implement
                todo!()
            }
            ActiveView::Multitrack => {
                if let Some(GetAny::Multitrack(multitrack)) = site.get_any(&source_path) {
                    let multitrack_data = MultitrackData::from(&*multitrack);
                    site_window.set_multitrack(multitrack_data);
                }
            }
            ActiveView::MultitrackGroup => {
                if let Some(GetAny::MultitrackGroup(multitrack_group)) = site.get_any(&source_path) {
                    let multitrack_group_data = MultitrackGroupData::from(&*multitrack_group);
                    site_window.set_multitrack_group(multitrack_group_data);
                }
            }
            ActiveView::Site => {
                let site_data = SiteData::from(&gui_context.context, &*site);
                site_window.set_site(site_data);
            }
            ActiveView::SiteGroup => {
                if let Some(GetAny::SiteGroup(site_group)) = site.get_any(&source_path) {
                    let site_group_data = SiteGroupData::from(&*site_group);
                    site_window.set_site_group(site_group_data);
                }
            }
            ActiveView::Track => {
                if let Some(GetAny::Track(track)) = site.get_any(&source_path) {
                    let track_data = TrackData::from(&*track);
                    site_window.set_track(track_data);
                }
            }
            ActiveView::ValidDir => {
                // TODO: Implement
                todo!()
            }
        }

        site_window.set_site_tree(site_tree_data);

        site_window.invoke_notify_updated();
    };

    slint::invoke_from_event_loop(update).unwrap();
}