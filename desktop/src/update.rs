// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use slint::ComponentHandle;

use faircamp_core::{GetAny, SourcePath};

use crate::{
    ArtistData,
    CatalogData,
    DashboardData,
    EditorState,
    GuiContext,
    MultitrackData,
    SiteData,
    SiteGroupData,
    TrackData,
    TrackGroupData,
    ViewType
};
use crate::navigation_data;

/// Update all visible state (used after we do an update triggered by a change
/// on the filesystem, where we don't know what has changed as granularly, or
/// respectively, where it would be very costly to implement granular
/// updates)
pub fn update(gui_context: &Arc<GuiContext>) {
    let gui_context = Arc::clone(&gui_context);

    let editor_window_weak = gui_context.editor_window_weak.clone();

    let site = gui_context.site_ref();

    let site_clone = Arc::clone(&site);
    let update = move || {
        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        let active_view = editor_state.get_active_view();

        let active_source_path = editor_state.get_active_source_path();
        let source_path = SourcePath::new(active_source_path.as_str().to_string());

        match active_view {
            ViewType::Artist => {
                if let Some(GetAny::Artist(artist)) = site.get_any(&source_path) {
                    let artist_data = ArtistData::from(&*artist);
                    editor_state.set_artist(artist_data);
                }
            }
            ViewType::Catalog => {
                if let Some(GetAny::Catalog(catalog)) = site.get_any(&source_path) {
                    let catalog_data = CatalogData::from(&*catalog);
                    editor_state.set_catalog(catalog_data);
                }
            }
            ViewType::Dashboard => {
                let dashboard_data = DashboardData::from(&gui_context, &*site);
                editor_state.set_dashboard(dashboard_data);
            }
            ViewType::InvalidDir => {
                // TODO: Implement something actually useful here (reload the
                // invalid dir if it has changed or load whatever is now in
                // its place)
                let dashboard_data = DashboardData::from(&gui_context, &*site);
                editor_state.set_dashboard(dashboard_data);
                editor_state.set_active_view(ViewType::Dashboard);
            }
            ViewType::Multitrack => {
                if let Some(GetAny::Multitrack(multitrack)) = site.get_any(&source_path) {
                    let multitrack_data = MultitrackData::from(&*multitrack, &site_clone);
                    editor_state.set_multitrack(multitrack_data);
                }
            }
            ViewType::Site => {
                let site_data = SiteData::from(&gui_context.context, &*site);
                editor_state.set_site(site_data);
            }
            ViewType::SiteGroup => {
                if let Some(GetAny::SiteGroup(site_group)) = site.get_any(&source_path) {
                    let site_group_data = SiteGroupData::from(&*site_group);
                    editor_state.set_site_group(site_group_data);
                }
            }
            ViewType::Track => {
                if let Some(GetAny::Track(track)) = site.get_any(&source_path) {
                    let track_data = TrackData::from(&*track);
                    editor_state.set_track(track_data);
                }
            }
            ViewType::TrackGroup => {
                if let Some(GetAny::TrackGroup(track_group)) = site.get_any(&source_path) {
                    let track_group_data = TrackGroupData::from(&*track_group);
                    editor_state.set_track_group(track_group_data);
                }
            }
            ViewType::ValidDir => {
                // TODO: Implement something actually useful here (reload the
                // invalid dir if it has changed or load whatever is now in
                // its place)
                let dashboard_data = DashboardData::from(&gui_context, &*site);
                editor_state.set_dashboard(dashboard_data);
                editor_state.set_active_view(ViewType::Dashboard);
            }
        }

        let navigation_data = navigation_data(&gui_context.context, &site);
        editor_state.set_navigation(navigation_data);

        editor_window.invoke_notify_updated();
    };

    slint::invoke_from_event_loop(update).unwrap();
}