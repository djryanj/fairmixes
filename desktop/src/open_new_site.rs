// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

use slint::{
    CloseRequestResponse,
    ComponentHandle,
    Model,
    SharedString,
    VecModel
};

use faircamp_core::{
    Artist,
    Cache,
    Catalog,
    Context,
    Processing,
    Release,
    SourceDir,
    Track
};

use crate::{
    ArtistData,
    CatalogData,
    CatalogGroupData,
    GetAny,
    GuiContext,
    GuiReporter,
    LogWindow,
    MultitrackData,
    MultitrackGroupData,
    SiteWindow,
    SplashWindow,
    TrackData,
    View
};
use crate::build;
use crate::preprocess;
use crate::site_tree;
use crate::watch;

pub fn open_new_site(catalog_dir: PathBuf) {
    let log_window = LogWindow::new().unwrap();

    log_window.show();

    let log_window_weak = log_window.as_weak();

    thread::spawn(move || {
        let build_dir = catalog_dir.join(".faircamp_build");
        let cache_dir = catalog_dir.join(".faircamp_cache");
        let exclude_patterns = Vec::new();
        let include_patterns = Vec::new();

        let context = Context {
            build_dir,
            cache_dir,
            catalog_dir,
            exclude_patterns,
            include_patterns
        };

        let reporter = GuiReporter::new();
        let processing = Processing::new(reporter);

        processing.reporter.set_log_window(Some(log_window_weak.clone()));

        // TODO: Handle error instead of unwrapping
        let cache = Cache::retrieve(
            &context,
            &processing
        ).unwrap();

        let cache = Mutex::new(cache);

        // TODO: Handle error instead of unwrap-ing (probably popup
        // with recommendation to restart)
        let catalog = Catalog::read(
            &cache,
            &context,
            &processing
        ).unwrap();

        if !catalog.unrecoverable_errors.is_empty() {
            // TODO: Show these in the interface, do not enable build button,
            // allow possibility to fix these!
        }

        let catalog = Arc::new(catalog);

        slint::invoke_from_event_loop({
            let log_window_weak_moving = log_window_weak.clone();

            move || {
                let log_window = log_window_weak_moving.unwrap();
                log_window.hide();

                show_site_window(
                    cache,
                    catalog,
                    context,
                    processing
                );
            }
        });
    });
}

fn show_site_window(
    cache: Mutex<Cache>,
    catalog: Arc<Catalog>,
    context: Context,
    processing: Processing<GuiReporter>
) {
    let site_window = SiteWindow::new().unwrap();

    let site_window_weak = site_window.as_weak();

    let gui_context = GuiContext::new(
        cache,
        catalog.clone(),
        context,
        processing,
        site_window_weak
    );

    let gui_context = Arc::new(gui_context);

    watch(Arc::clone(&gui_context));

    site_window.window().on_close_requested(|| {
        slint::quit_event_loop().unwrap();
        CloseRequestResponse::HideWindow
    });

    site_window.set_path(catalog.title(&gui_context.context).into());
    site_window.show().unwrap();

    let errors: Vec<SharedString> = catalog.errors()
        .iter()
        .map(|error| error.into())
        .collect::<Vec<SharedString>>();

    let errors_model = Rc::new(VecModel::from(errors.clone()));

    site_window.set_errors(errors_model.into());

    // Register site tree

    let site_tree_data = site_tree(&catalog);

    site_window.set_site_tree(site_tree_data);

    let site_window_weak = site_window.as_weak();
    site_window.on_filter_site_tree(move |query| {
        let site_window = site_window_weak.unwrap();
        let site_tree_data = site_window.get_site_tree();

        for (row_index, artist) in site_tree_data.artists.iter().enumerate() {
            let mut artist_cloned = artist.clone();
            artist_cloned.filtered = !artist.label.as_str().contains(query.as_str());
            site_tree_data.artists.set_row_data(row_index, artist_cloned);
        }

        for (row_index, dir) in site_tree_data.dirs.iter().enumerate() {
            let mut dir_cloned = dir.clone();
            dir_cloned.filtered = !dir.label.as_str().contains(query.as_str());
            site_tree_data.dirs.set_row_data(row_index, dir_cloned);
        }

        for (row_index, release) in site_tree_data.releases.iter().enumerate() {
            let mut release_cloned = release.clone();
            release_cloned.filtered = !release.label.as_str().contains(query.as_str());
            site_tree_data.releases.set_row_data(row_index, release_cloned);
        }
    });

    // Register catalog settings

    let catalog_data_outer = {
        let base_url = catalog.base_url
            .as_ref()
            .map(|base_url| base_url.with_trailing_slash.as_str())
            .unwrap_or("")
            .into();

        let clean_urls = catalog.clean_urls;

        let title = catalog.title
            .as_ref()
            .map(|title| title.as_str())
            .unwrap_or("")
            .into();

        CatalogData {
            base_url,
            clean_urls,
            title
        }
    };

    site_window.set_catalog(catalog_data_outer);

    site_window.on_persist_artist({
        let gui_context_moving = Arc::clone(&gui_context);

        move |artist_data| {
            let mut mutation = |artist_mut: &mut Artist| {
                artist_mut.offline = artist_data.offline;
                artist_mut.name = to_string_option(&artist_data.name);
                artist_mut.unlisted = artist_data.unlisted;

                artist_mut.write_manifest(&gui_context_moving.context)
            };

            let source_dir = SourceDir::new(artist_data.source_dir.to_string());
            gui_context_moving.update_artist(&mut mutation, &source_dir);
        }
    });

    site_window.on_persist_catalog({
        let gui_context_moving = Arc::clone(&gui_context);

        move |catalog_data| {
            let mut catalog_mut = gui_context_moving.get_catalog_mut();

            catalog_mut.clean_urls = catalog_data.clean_urls;

            // TODO: Needs to be checked for correct URL value (already in the UI)
            // catalog_mut.base_url = to_string_option(&catalog_data.base_url);

            catalog_mut.title = to_string_option(&catalog_data.title);

            catalog_mut.write_manifest(&gui_context_moving.context);

            gui_context_moving.replace_catalog(catalog_mut);
        }
    });

    site_window.on_persist_multitrack({
        let gui_context_moving = Arc::clone(&gui_context);

        move |release_data| {
            let mut mutation = |release_mut: &mut Release| {
                release_mut.offline = release_data.offline;
                release_mut.title_from_manifest = to_string_option(&release_data.title);
                release_mut.unlisted = release_data.unlisted;

                release_mut.write_manifest(&gui_context_moving.context)
            };

            let source_dir = SourceDir::new(release_data.source_dir.to_string());
            gui_context_moving.update_release(&mut mutation, &source_dir);
        }
    });

    site_window.on_persist_track({
        let gui_context_moving = Arc::clone(&gui_context);

        move |track_data| {
            let mut mutation = |track_mut: &mut Track| {
                track_mut.offline = track_data.offline;
                track_mut.title_from_manifest = to_string_option(&track_data.title);
                track_mut.unlisted = track_data.unlisted;

                track_mut.write_manifest(&gui_context_moving.context)
            };

            let source_dir = SourceDir::new(track_data.source_dir.to_string());
            gui_context_moving.update_track(&mut mutation, &source_dir);
        }
    });

    site_window.on_view({
        let gui_context_moving = Arc::clone(&gui_context);
        let site_window_weak = site_window.as_weak();

        move |source_dir_str| {
            let site_window = site_window_weak.unwrap();
            let source_dir = SourceDir::new(source_dir_str.as_str().to_string());

            match gui_context_moving.get_any(&source_dir) {
                Some(GetAny::Artist(artist)) => {
                    let artist_data = {
                        let display_name = artist.name().into();
                        let name = to_shared_string(&artist.name);
                        let offline = artist.offline;
                        let source_dir = SharedString::from(artist.source_dir.filesystem_relative());
                        let unlisted = artist.unlisted;

                        ArtistData {
                            display_name,
                            name,
                            offline,
                            source_dir,
                            unlisted
                        }
                    };

                    site_window.set_artist(artist_data);
                    site_window.set_active_view(View::Artist);
                }
                Some(GetAny::Catalog(catalog)) => {
                    site_window.set_active_view(View::Catalog);
                    // TODO: set_catalog?
                }
                Some(GetAny::CatalogGroup(catalog_group)) => {
                    // TODO
                }
                Some(GetAny::Multitrack(release)) => {
                    let multitrack_data = {
                        let display_title = release.title().into();
                        let offline = release.offline;
                        let source_dir = SharedString::from(release.source_dir.filesystem_relative());
                        let title = to_shared_string(&release.title_from_manifest);
                        let unlisted = release.unlisted;

                        MultitrackData {
                            display_title,
                            offline,
                            source_dir,
                            title,
                            unlisted
                        }
                    };

                    site_window.set_multitrack(multitrack_data);
                    site_window.set_active_view(View::Multitrack);
                }
                Some(GetAny::MultitrackGroup(multitrack_group)) => {
                    // TODO
                }
                Some(GetAny::Track(track)) => {
                    let track_data = {
                        let display_title = track.title().into();
                        let offline = track.offline;
                        let source_dir = SharedString::from(track.source_dir.filesystem_relative());
                        let title = to_shared_string(&track.title_from_manifest);

                        let unlisted = track.unlisted;

                        TrackData {
                            display_title,
                            offline,
                            source_dir,
                            title,
                            unlisted
                        }
                    };

                    site_window.set_track(track_data);
                    site_window.set_active_view(View::Track);
                }
                None => {
                    // TODO: Popup/warning?
                }
            }
        }
    });

    // Set up various handlers

    site_window.on_about(move || {
        let splash_window = SplashWindow::new().unwrap();

        let splash_window_weak = splash_window.as_weak();
        splash_window.on_close(move || {
            splash_window_weak.unwrap().window().hide();
        });

        splash_window.show();
    });

    site_window.on_build({
        let gui_context_moving = Arc::clone(&gui_context);

        move || {
            build(&gui_context_moving);
        }
    });

    site_window.on_preprocess({
        let gui_context_moving = Arc::clone(&gui_context);

        move || {
            preprocess(&gui_context_moving);
        }
    });

    site_window.on_open_url(move |url| {
        if webbrowser::open(url.as_str()).is_err() {
            // TODO: Show graphical popup
            eprintln!("Could not open browser");
            return;
        }
    });

    site_window.on_view_log({
        let gui_context_moving = Arc::clone(&gui_context);

        move || {
            let log_window = LogWindow::new().unwrap();

            log_window.show();

            let log_window_weak = log_window.as_weak();

            gui_context_moving.processing.reporter.set_log_window(Some(log_window_weak.clone()));
        }
    });

    site_window.set_build_enabled(true);
}

fn to_shared_string(string_option: &Option<String>) -> SharedString {
    match string_option {
        Some(string) => SharedString::from(string.as_str()),
        None => SharedString::new()
    }
}

/// Takes a SharedString (from slint) and turns it into a None (if empty) or a
/// Some(String).
fn to_string_option(shared_string: &SharedString) -> Option<String> {
    let trimmed_str = shared_string.as_str().trim();

    match trimmed_str.is_empty() {
        true => None,
        false => Some(trimmed_str.to_string())
    }
}
