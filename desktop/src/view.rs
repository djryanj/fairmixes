// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use indoc::formatdoc;
use slint::{
    ComponentHandle,
    SharedString
};

use faircamp_core::{GetAny, SourcePath};

use crate::{
    ActiveView,
    ArtistData,
    CatalogData,
    DashboardData,
    EditorActions,
    EditorState,
    EditorWindow,
    GuiContext,
    InvalidDirData,
    MultitrackData,
    SiteData,
    SiteGroupData,
    TrackData,
    TrackGroupData,
    ValidDirData
};
use crate::popup;

pub fn bind_view(
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext>
) {
    let gui_context = Arc::clone(&gui_context);
    let editor_actions = editor_window.global::<EditorActions>();
    let editor_window_weak = editor_window.as_weak();

    editor_actions.on_view(move |pane, section, source_path_shared| {
        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        let source_path = SourcePath::new(source_path_shared.as_str().to_string());

        match gui_context.get_any(&source_path) {
            Some(GetAny::Artist(artist)) => {
                let artist_data = ArtistData::from(&*artist);

                editor_state.set_artist(artist_data);
                editor_state.set_active_view(ActiveView::Artist);
            }
            Some(GetAny::Catalog(catalog)) => {
                let catalog_data = CatalogData::from(&*catalog);

                editor_state.set_catalog(catalog_data);
                editor_state.set_active_view(ActiveView::Catalog);
            }
            Some(GetAny::InvalidDir(invalid_dir)) => {
                let invalid_dir_data = InvalidDirData::from(&*invalid_dir);

                editor_state.set_invalid_dir(invalid_dir_data);
                editor_state.set_active_view(ActiveView::InvalidDir);
            }
            Some(GetAny::Multitrack(multitrack)) => {
                let site = gui_context.site_ref();

                let multitrack_data = MultitrackData::from(&*multitrack, &site);

                editor_state.set_multitrack(multitrack_data);
                editor_state.set_active_view(ActiveView::Multitrack);
            }
            Some(GetAny::Site(site)) => {
                let site_data = SiteData::from(&gui_context.context, &*site);
                editor_state.set_site(site_data);
                editor_state.set_active_view(ActiveView::Site);
            }
            Some(GetAny::SiteGroup(site_group)) => {
                let site_group_data = SiteGroupData::from(&*site_group);

                editor_state.set_site_group(site_group_data);
                editor_state.set_active_view(ActiveView::SiteGroup);
            }
            Some(GetAny::Track(track)) => {
                let track_data = TrackData::from(&*track);

                editor_state.set_track(track_data);
                editor_state.set_active_view(ActiveView::Track);
            }
            Some(GetAny::TrackGroup(track_group)) => {
                let track_group_data = TrackGroupData::from(&*track_group);

                editor_state.set_track_group(track_group_data);
                editor_state.set_active_view(ActiveView::TrackGroup);
            }
            Some(GetAny::ValidDir(valid_dir)) => {
                let valid_dir_data = {
                    let dir_name = SharedString::from(valid_dir.dir_name());

                    ValidDirData {
                        dir_name
                    }
                };

                editor_state.set_valid_dir(valid_dir_data);

                editor_state.set_active_view(ActiveView::ValidDir);
            }
            None => {
                let message = formatdoc!("
                    The requested resource was not found at the path {source_path_shared},
                    maybe it has been moved/renamed/removed in the meantime?
                ");

                popup::spawn_from_slint_thread(message);
            }
        }

        editor_state.set_active_source_path(source_path_shared);
        editor_state.set_active_pane(pane);
        editor_state.set_active_section(section);
    });
}

pub fn bind_view_dashboard(
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext>
) {
    let gui_context = Arc::clone(&gui_context);
    let editor_actions = editor_window.global::<EditorActions>();
    let editor_window_weak = editor_window.as_weak();

    editor_actions.on_view_dashboard(move || {
        let site = gui_context.site_ref();
        let dashboard_data = DashboardData::from(&gui_context.context, &*site);

        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        editor_state.set_dashboard(dashboard_data);
        editor_state.set_active_view(ActiveView::Dashboard);
    });
}
