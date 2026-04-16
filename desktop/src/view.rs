// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use indoc::formatdoc;
use slint::{
    ComponentHandle,
    SharedString
};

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
    InvalidDirData,
    MultitrackData,
    SiteData,
    SiteGroupData,
    SiteWindow,
    TrackData,
    TrackGroupData,
    ValidDirData
};
use crate::spawn_popup;

pub fn bind_view<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    site_window: &SiteWindow
) {
    let gui_context = Arc::clone(&gui_context);
    let site_window_weak = site_window.as_weak();

    site_window.global::<Globals>().on_view(move |pane, source_path_shared| {
        let site_window = site_window_weak.unwrap();
        let source_path = SourcePath::new(source_path_shared.as_str().to_string());

        match gui_context.get_any(&source_path) {
            Some(GetAny::Artist(artist)) => {
                let artist_data = ArtistData::from(&*artist);

                site_window.set_artist(artist_data);
                site_window.set_active_view(ActiveView::Artist);
            }
            Some(GetAny::Catalog(catalog)) => {
                let catalog_data = CatalogData::from(&*catalog);

                site_window.set_catalog(catalog_data);
                site_window.set_active_view(ActiveView::Catalog);
            }
            Some(GetAny::InvalidDir(invalid_dir)) => {
                let invalid_dir_data = InvalidDirData::from(&*invalid_dir);

                site_window.set_invalid_dir(invalid_dir_data);
                site_window.set_active_view(ActiveView::InvalidDir);
            }
            Some(GetAny::Multitrack(multitrack)) => {
                let site = gui_context.site_ref();

                let multitrack_data = MultitrackData::from(&*multitrack, &site);

                site_window.set_multitrack(multitrack_data);
                site_window.set_active_view(ActiveView::Multitrack);
            }
            Some(GetAny::Site(site)) => {
                let site_data = SiteData::from(&gui_context.context, &*site);
                site_window.set_site(site_data);
                site_window.set_active_view(ActiveView::Site);
            }
            Some(GetAny::SiteGroup(site_group)) => {
                let site_group_data = SiteGroupData::from(&*site_group);

                site_window.set_site_group(site_group_data);
                site_window.set_active_view(ActiveView::SiteGroup);
            }
            Some(GetAny::Track(track)) => {
                let track_data = TrackData::from(&*track);

                site_window.set_track(track_data);
                site_window.set_active_view(ActiveView::Track);
            }
            Some(GetAny::TrackGroup(track_group)) => {
                let track_group_data = TrackGroupData::from(&*track_group);

                site_window.set_track_group(track_group_data);
                site_window.set_active_view(ActiveView::TrackGroup);
            }
            Some(GetAny::ValidDir(valid_dir)) => {
                let valid_dir_data = {
                    let dir_name = SharedString::from(valid_dir.dir_name());

                    ValidDirData {
                        dir_name
                    }
                };

                site_window.set_valid_dir(valid_dir_data);

                site_window.set_active_view(ActiveView::ValidDir);
            }
            None => {
                let message = formatdoc!("
                    The requested resource was not found at the path {source_path_shared},
                    maybe it has been moved/renamed/removed in the meantime?
                ");

                spawn_popup(message);
            }
        }

        site_window.global::<Globals>().set_active_source_path(source_path_shared);
        site_window.global::<Globals>().set_active_pane(pane);
    });
}
