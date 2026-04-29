// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

use chrono::{DateTime, NaiveDate};
use rfd::FileDialog;
use slint::{
    CloseRequestResponse,
    ComponentHandle,
    Model,
    ModelRc,
    SharedString,
    VecModel
};
use url::Url;

use faircamp_core::{
    Cache,
    Context,
    FilesystemSafeString,
    Link,
    Permalink,
    PodcastCategory,
    Price,
    Processing,
    Site,
    SiteMetadata,
    Synopsis
};

use crate::{
    AttributeData,
    Globals,
    GuiContext,
    GuiReporter,
    LabelsAndValues,
    LogWindow,
    ObjectId,
    SiteData,
    SiteWindow
};
use crate::about;
use crate::build;
use crate::create_artist;
use crate::create_catalog;
use crate::fold;
use crate::navigation_data;
use crate::open_url;
use crate::persist;
use crate::preprocess;
use crate::view;
use crate::watch;

pub fn open_editor(site_dir: PathBuf) {
    let log_window = LogWindow::new().unwrap();

    log_window.show().unwrap();

    let log_window_weak = log_window.as_weak();

    thread::spawn(move || {
        let build_dir = site_dir.join(".faircamp_build");
        let cache_dir = site_dir.join(".faircamp_cache");
        let exclude_patterns = Vec::new();
        let include_patterns = Vec::new();

        let context = Context {
            build_dir,
            cache_dir,
            exclude_patterns,
            include_patterns,
            site_dir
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
        let site = Site::read(
            &cache,
            &context,
            &processing
        ).unwrap();

        if !site.unrecoverable_errors.is_empty() {
            // TODO: Show these in the interface, do not enable build button,
            // allow possibility to fix these!
        }

        let site = Arc::new(site);

        let log_window_weak_moving = log_window_weak.clone();
        let event_loop_closure = move || {
            let log_window = log_window_weak_moving.unwrap();
            log_window.hide().unwrap();

            show_site_window(
                cache,
                context,
                processing,
                site
            );
        };

        slint::invoke_from_event_loop(event_loop_closure).unwrap();
    });
}

fn show_site_window(
    cache: Mutex<Cache>,
    context: Context,
    processing: Processing<GuiReporter>,
    site: Arc<Site>
) {
    let site_window = SiteWindow::new().unwrap();

    let site_window_weak = site_window.as_weak();

    let (gui_context, watcher_bypass_receiver) = GuiContext::new(
        cache,
        context,
        processing,
        site.clone(),
        site_window_weak
    );

    let gui_context = Arc::new(gui_context);

    watch(Arc::clone(&gui_context), watcher_bypass_receiver);

    site_window.on_close(|| slint::quit_event_loop().unwrap());

    site_window.window().on_close_requested(|| {
        slint::quit_event_loop().unwrap();
        CloseRequestResponse::HideWindow
    });

    let site_title = site.title(&gui_context.context);

    site_window.set_path(site_title.into());
    site_window.show().unwrap();

    // TODO: These errors are actually already granularly shown for each object (?)
    // We can probably move away from this and replace this with only the global
    // errors in the sense of permalink conflicts and such (currently missing)
    // TODO: Maybe some kind of "dashboard" would be great to accomodate all of that,
    // plus recommendations, stats etc.
    let errors: Vec<SharedString> = site.global_errors()
        .iter()
        // TODO: Utilize the entire Error (i.e. create a matching "ErrorData"
        // struct on the slint side and pass and use that)
        .map(|error| error.text().into())
        .collect::<Vec<SharedString>>();

    let errors_model = Rc::new(VecModel::from(errors.clone()));

    site_window.set_errors(errors_model.into());

    // Register site tree

    let navigation_data = navigation_data(&gui_context.context, &site);

    site_window.set_navigation(navigation_data);

    let site_window_weak = site_window.as_weak();
    site_window.on_filter_navigation(move |query| {
        let site_window = site_window_weak.unwrap();
        let navigation_data = site_window.get_navigation();

        for (row_index, artist) in navigation_data.artists.iter().enumerate() {
            let mut artist_cloned = artist.clone();
            artist_cloned.filtered = !artist.label.as_str().contains(query.as_str());
            navigation_data.artists.set_row_data(row_index, artist_cloned);
        }

        for (row_index, release) in navigation_data.releases.iter().enumerate() {
            let mut release_cloned = release.clone();
            release_cloned.filtered = !release.label.as_str().contains(query.as_str());
            navigation_data.releases.set_row_data(row_index, release_cloned);
        }

        for (row_index, tree_item) in navigation_data.tree.iter().enumerate() {
            let mut tree_item_cloned = tree_item.clone();
            tree_item_cloned.filtered = !tree_item.label.as_str().contains(query.as_str());
            navigation_data.tree.set_row_data(row_index, tree_item_cloned);
        }
    });

    // Register site settings

    let site_data = SiteData::from(&gui_context.context, &*site);
    site_window.set_site(site_data);

    persist::bind_persist_manifest(&gui_context, &site_window);
    persist::bind_persist_set(&gui_context, &site_window);

    let gui_context_clone = Arc::clone(&gui_context);
    site_window.global::<Globals>().on_image(move |path, source_path| {
        let path = gui_context_clone.context.site_dir
            .join(source_path)
            .join(path);

        match slint::Image::load_from_path(&path) {
            Ok(image) => image,
            Err(err) => {
                let message = format!("Could not load image ({err})");
                eprintln!("{message}");
                slint::Image::default()
            }
        }
    });

    let gui_context_clone = Arc::clone(&gui_context);
    let site_window_weak = site_window.as_weak();
    site_window.global::<Globals>().on_select_image(move |id| {
        let start_dir  = gui_context_clone.context.site_dir
            .join(&id.source_path);

        let file_option = FileDialog::new()
            .add_filter("Supported image (.gif|.jpg|.jpeg|.png|.webp)", &["gif", "jpg", "jpeg", "png", "webp"])
            .set_directory(start_dir)
            .pick_file();

        if let Some(file) = file_option {
            let site_window = site_window_weak.unwrap();
            let value = SharedString::from(file.display().to_string());

            match id.object_id {
                ObjectId::Artist => {
                    persist::persist_artist(
                        &gui_context_clone,
                        id,
                        0,
                        site_window,
                        value
                    )
                }
                ObjectId::Catalog => {
                    persist::persist_catalog(
                        &gui_context_clone,
                        id,
                        0,
                        site_window,
                        value
                    )
                }
                ObjectId::Multitrack => {
                    persist::persist_multitrack(
                        &gui_context_clone,
                        id,
                        0,
                        site_window,
                        value
                    )
                }
                ObjectId::Track => {
                    persist::persist_track(
                        &gui_context_clone,
                        id,
                        0,
                        site_window,
                        value
                    )
                }
                _ => unimplemented!()
            }
        } else {
            false
        }
    });

    site_window.global::<Globals>().on_open_in_file_browser({
        let gui_context_moving = Arc::clone(&gui_context);

        move |source_path| {
            let path = gui_context_moving.context.site_dir.join(source_path);

            if let Err(err) = opener::open(&path) {
                // TODO: Error pop-up or such
                eprintln!("{err}");
            }
        }
    });

    site_window.global::<Globals>().on_open_url(open_url);

    site_window.global::<Globals>().on_apply_states(move |states, values| {
        let mut active_values = Vec::new();

        for (active, value) in states.iter().zip(values.iter()) {
            if active {
                active_values.push(value);
            }
        }

        active_values.join(",").into()
    });

    site_window.global::<Globals>().on_get_index(move |value, values| {
        for (index, iterated_value) in values.iter().enumerate() {
            if !value.is_empty() && value == iterated_value {
                return index as i32;
            }
        }

        0
    });

    site_window.global::<Globals>().on_get_states(move |value, values| {
        let active_values = value
            .split(',')
            .collect::<Vec<_>>();

        let states = values
            .iter()
            .map(|value| active_values.contains(&value.as_str()))
            .collect::<Vec<_>>();

        ModelRc::from(Rc::new(VecModel::from(states)))
    });

    // AttributesField-related globals

    site_window.global::<Globals>().on_deserialize_attributes(move |string| {
        let mut lines = string.lines().peekable();
        let mut attributes = Vec::new();

        while lines.peek().is_some() {
            let key = lines.next().unwrap().into();
            let value = lines.next().unwrap().into();

            let attribute = AttributeData {
                key,
                value
            };

            attributes.push(attribute);
        }

        if attributes.is_empty() {
            let attribute = AttributeData {
                key: SharedString::new(),
                value: SharedString::new()
            };

            attributes.push(attribute);
        }

        ModelRc::from(Rc::new(VecModel::from(attributes)))
    });

    site_window.global::<Globals>().on_extend_attributes(move |attributes| {
        let mut extended_attributes = attributes
            .iter()
            .collect::<Vec<_>>();

        let attribute = AttributeData {
            key: SharedString::new(),
            value: SharedString::new()
        };

        extended_attributes.push(attribute);

        ModelRc::from(Rc::new(VecModel::from(extended_attributes)))
    });

    site_window.global::<Globals>().on_serialize_attributes(move |attributes| {
        attributes
            .iter()
            .filter_map(|attribute| {
                let key = attribute.key.trim();
                let value = attribute.value.trim();

                if key.is_empty() && value.is_empty() {
                    None
                } else {
                    Some(format!("{key}\n{value}"))
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            .into()
    });

    site_window.global::<Globals>().on_validate_links(move |attributes| {
        attributes
            .iter()
            .all(|attribute| {
                let label = attribute.key.trim();
                let target = attribute.value.trim();

                (label.is_empty() && target.is_empty()) ||
                (!label.is_empty() && !target.is_empty() && Link::new(label, target).is_ok())
            })
    });

    // ItemsField-related globals

    site_window.global::<Globals>().on_deserialize_items(move |string| {
        let mut items = Vec::new();

        for line in string.lines() {
            items.push(SharedString::from(line));
        }

        if items.is_empty() {
            items.push(SharedString::new());
        }

        ModelRc::from(Rc::new(VecModel::from(items)))
    });

    site_window.global::<Globals>().on_extend_items(move |items| {
        let mut extended_items = items
            .iter()
            .collect::<Vec<_>>();

        extended_items.push(SharedString::new());

        ModelRc::from(Rc::new(VecModel::from(extended_items)))
    });

    site_window.global::<Globals>().on_serialize_items(move |items| {
        items
            .iter()
            .filter_map(|item| {
                let value = item.trim();

                if value.is_empty() {
                    None
                } else {
                    Some(value.to_string())
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            .into()
    });

    let gui_context_clone = Arc::clone(&gui_context);
    site_window.global::<Globals>().on_validate_assets(move |items| {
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

    // end ItemsField-related

    site_window.global::<Globals>().on_split_lines(move |values| {
        values
            .iter()
            .map(|shared_string| shared_string.to_string())
            .collect::<Vec<_>>()
            .join("\n")
            .into()
    });

    site_window.global::<Globals>().on_unsplit_lines(move |value| {
        let values = value
            .lines()
            .filter_map(|line| {
                let line_trimmed = line.trim();

                if line_trimmed.is_empty() {
                    None
                } else {
                    Some(SharedString::from(line_trimmed))
                }
            })
            .collect::<Vec<_>>();

        ModelRc::from(Rc::new(VecModel::from(values)))
    });

    site_window.global::<Globals>().on_validate_date(move |value| {
        match NaiveDate::parse_from_str(&value, "%Y-%m-%d") {
            Ok(_) => SharedString::new(),
            Err(err) => SharedString::from(err.to_string())
        }
    });

    site_window.global::<Globals>().on_validate_datetime(move |value| {
        match DateTime::parse_from_rfc3339(&value) {
            Ok(_) => SharedString::new(),
            Err(err) => SharedString::from(err.to_string())
        }
    });

    site_window.global::<Globals>().on_validate_download_codes(move |value| {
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

    site_window.global::<Globals>().on_validate_podcast_categories(move |value| {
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

    site_window.global::<Globals>().on_validate_site_metadata(move |value| {
        SiteMetadata::parse(&value)
            .err()
            .as_deref()
            .unwrap_or("")
            .into()
    });

    site_window.global::<Globals>().set_max_synopsis_chars(Synopsis::MAX_CHARS as i32);

    let download_formats_data = LabelsAndValues::from_download_formats();
    site_window.global::<Globals>().set_download_formats(download_formats_data);

    let feed_types_data = LabelsAndValues::from_feed_types();
    site_window.global::<Globals>().set_feed_types(feed_types_data);

    let site_languages_data = LabelsAndValues::from_faircamp_translations();
    site_window.global::<Globals>().set_site_languages(site_languages_data);

    site_window.global::<Globals>().on_validate_filesystem_safe_string(move |string| {
        match FilesystemSafeString::validate(string.as_str()) {
            Ok(()) => SharedString::new(),
            Err(valid_suggestion) => SharedString::from(valid_suggestion)
        }
    });

    site_window.global::<Globals>().on_validate_permalink(move |permalink| {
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

    site_window.global::<Globals>().on_validate_price(move |price| {
        match Price::try_from(price.as_str()) {
            Ok(_) => SharedString::new(),
            Err(err) => SharedString::from(err.to_string())
        }
    });

    site_window.global::<Globals>().on_validate_synopsis(move |synopsis| {
        match Synopsis::try_from(synopsis.as_str()) {
            Ok(_) => 0,
            Err(chars_count) => chars_count as i32
        }
    });

    site_window.global::<Globals>().on_validate_url(move |url| {
        match Url::parse(url.as_str()) {
            Ok(_) => SharedString::new(),
            Err(err) => SharedString::from(err.to_string())
        }
    });

    // Bind on_toggle_folded handler that is called when the user
    // folds/unfolds things in the navigation sidebar

    fold::bind_flat_navigation_toggle_folded(&site_window);
    fold::bind_tree_navigation_toggle_folded(&site_window);

    // Bind on_view handler that is called when we navigate (e.g.) through the
    // site tree

    view::bind_view(&gui_context, &site_window);

    // Set up various handlers

    about::bind_about(&site_window);

    // Bind save notification callback
    let site_window_weak = site_window.as_weak();
    site_window.global::<Globals>().on_notify_saved(move || {
        let site_window = site_window_weak.unwrap();
        site_window.invoke_notify_saved();
    });

    site_window.on_build({
        let gui_context_moving = Arc::clone(&gui_context);

        move || {
            build(&gui_context_moving);
        }
    });

    create_artist::bind_create_artist(&gui_context, &site_window);
    create_catalog::bind_create_catalog(&gui_context, &site_window);

    site_window.on_preprocess({
        let gui_context_moving = Arc::clone(&gui_context);

        move || {
            preprocess(&gui_context_moving);
        }
    });

    site_window.on_view_log({
        let gui_context_moving = Arc::clone(&gui_context);

        move || {
            let log_window = LogWindow::new().unwrap();

            log_window.show().unwrap();

            let log_window_weak = log_window.as_weak();

            gui_context_moving.processing.reporter.set_log_window(Some(log_window_weak.clone()));
        }
    });

    site_window.set_build_enabled(true);
}
