// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

use indoc::formatdoc;
use rfd::FileDialog;
use slint::{
    CloseRequestResponse,
    Color,
    ComponentHandle,
    Model,
    ModelRc,
    SharedString,
    VecModel,
    Weak
};

use faircamp_core::SUPPORTED_IMAGE_EXTENSIONS;
use faircamp_core::{
    Cache,
    Context,
    Oklch,
    Processing,
    ProcessingMessageCategory,
    Site,
    ThemeBase
};
use faircamp_util::deduplicate_filename;

use crate::{
    AttributeData,
    DashboardData,
    EditorActions,
    EditorConfig,
    EditorMode,
    EditorState,
    EditorThemePalette,
    EditorWindow,
    Globals,
    GuiContext,
    GuiReporterReceiver,
    GuiReporterSender,
    LabelsAndValues,
    LogLineData,
    ObjectId,
    ViewType
};
use crate::editor_actions::{
    bind_add_tracks_from_audio_files,
    bind_build,
    bind_create_artist,
    bind_create_catalog,
    bind_create_multitrack,
    bind_create_release_from_audio_files,
    bind_create_release_from_directory,
    bind_create_track,
    bind_delete,
    bind_dispatch,
    bind_flat_navigation_toggle_folding,
    bind_font_size_callbacks,
    bind_preprocess,
    bind_show_about,
    bind_tree_navigation_toggle_folding,
    bind_view,
    bind_view_dashboard
};
use crate::editor_serde;
use crate::gui_reporter;
use crate::mappings;
use crate::navigation_data;
use crate::open_url;
use crate::persist;
use crate::popup;
use crate::preview;
use crate::supported_image_files_filter_label;
use crate::validation;
use crate::watch;

pub fn open_editor(
    editor_config: Arc<Mutex<EditorConfig>>,
    site_dir: PathBuf
) {
    let editor_window = EditorWindow::new().unwrap();

    let editor_actions = editor_window.global::<EditorActions>();
    let editor_state = editor_window.global::<EditorState>();

    editor_actions.on_close(|| {
        slint::quit_event_loop().unwrap()
    });

    editor_window.window().on_close_requested(|| {
        slint::quit_event_loop().unwrap();
        CloseRequestResponse::HideWindow
    });

    editor_state.set_mode(EditorMode::Launch);
    editor_state.set_window_title(SharedString::from("Launching Faircamp"));

    editor_window.show().unwrap();

    let editor_window_weak = editor_window.as_weak();

    thread::spawn(move || {
        let build_dir = site_dir.join(".faircamp_build");
        let cache_dir = site_dir.join(".faircamp_cache");

        let context = Context::new(
            build_dir,
            cache_dir,
            site_dir
        );

        if context.ffmpeg.is_none() {
            let message = formatdoc!("
                FFmpeg could not be found. This is likely a problem with your
                installation. If you built Faircamp yourself, make sure to
                install ffmpeg on your system. You can also compile faircamp with
                --features use-bundled-ffmpeg and place an ffmpeg executable
                next to the faircamp executable if you prefer not to install
                ffmpeg system-wide.

                You can continue to use the editor regardless, but anytime you
                build or preprocess the site it will abort and you will
                encounter this error again.
            ");

            popup::spawn_from_side_thread(message);
        }

        let (reporter_receiver, reporter_sender) = gui_reporter();

        let processing = Processing::new(reporter_sender);

        let cache = match Cache::retrieve(
            &context,
            &processing
        ) {
            Ok(cache) => cache,
            Err(error) => {
                let cache_dir = context.cache_dir.display();
                let message = formatdoc!("
                    Cache retrieval failed due to an io error ({error}).
                    This means that a file or folder inside the cache, or even the cache folder itself, could not be deleted or written to.
                    Ensure that the cache directory {cache_dir} is accessible and writeable, then reopen the site in the editor.
                ");

                popup::spawn_from_side_thread(message);

                return;
            }
        };

        let cache = Mutex::new(cache);

        let site = match Site::read(
            &cache,
            &context,
            &processing
        ) {
            Ok(site) => site,
            Err(error) => {
                let site_dir = context.site_dir.display();
                let message = formatdoc!("
                    Reading the site failed due to an io error ({error}).
                    This means that a file or folder inside the site, or even the site folder itself, could not be read.
                    Ensure that the site directory {site_dir} is accessible and readable, then reopen the site in the editor.
                ");

                popup::spawn_from_side_thread(message);

                return;
            }
        };

        let site = Arc::new(site);

        let activate_editor_closure = move || {
            activate_editor_window(
                cache,
                context,
                editor_config,
                editor_window_weak,
                processing,
                reporter_receiver,
                site
            );
        };

        slint::invoke_from_event_loop(activate_editor_closure).unwrap();
    });
}

fn activate_editor_window(
    cache: Mutex<Cache>,
    context: Context,
    editor_config: Arc<Mutex<EditorConfig>>,
    editor_window_weak: Weak<EditorWindow>,
    processing: Processing<GuiReporterSender>,
    mut reporter_receiver: GuiReporterReceiver,
    site: Arc<Site>
) {
    let editor_window = editor_window_weak.unwrap();
    let editor_actions = editor_window.global::<EditorActions>();
    let editor_state = editor_window.global::<EditorState>();

    let globals = editor_window.global::<Globals>();

    let editor_window_weak = editor_window.as_weak();
    let (gui_context, watcher_bypass_receiver) = GuiContext::new(
        cache,
        context,
        editor_config,
        editor_window_weak,
        processing,
        site.clone()
    );

    let gui_context = Arc::new(gui_context);

    if let Err(err) = watch(Arc::clone(&gui_context), watcher_bypass_receiver) {
        let message = formatdoc!("
            The filesystem watcher could not be started. Any updates to the
            site directory you make directly on disk (e.g. using your file
            browser or text editor) will not be registered by the graphical
            editor. You are very welcome to report this issue in the
            project's issue tracker (error details are included below).

            {err}
        ");

        popup::spawn_from_slint_thread(message);
    }

    let site_title = site.forced_title(&gui_context.context);

    let window_title = format!("{site_title} - Faircamp");

    editor_state.set_window_title(window_title.into());

    // Bind validation callbacks and properties

    validation::bind(&editor_window, &gui_context);

    // Register site tree

    let navigation_data = navigation_data(&gui_context.context, &site);

    editor_state.set_navigation(navigation_data);

    {
        let gui_context = Arc::clone(&gui_context);

        editor_actions.on_open_build_dir(move || {
            if let Err(err) = opener::open(&gui_context.context.build_dir) {
                let message = format!("Could not open file browser: {err}");
                popup::spawn_from_slint_thread(&message);
            }
        });
    }

    {
        let gui_context = Arc::clone(&gui_context);

        editor_actions.on_open_cache_dir(move || {
            if let Err(err) = opener::open(&gui_context.context.cache_dir) {
                let message = format!("Could not open file browser: {err}");
                popup::spawn_from_slint_thread(&message);
            }
        });
    }

    {
        let gui_context = Arc::clone(&gui_context);

        editor_actions.on_open_site_dir(move || {
            if let Err(err) = opener::open(&gui_context.context.site_dir) {
                let message = format!("Could not open file browser: {err}");
                popup::spawn_from_slint_thread(&message);
            }
        });
    }

    let editor_window_weak = editor_window.as_weak();
    editor_actions.on_filter_navigation(move |query| {
        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();
        let navigation_data = editor_state.get_navigation();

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

    persist::bind_persist_manifest(
        &editor_window,
        &gui_context
    );

    persist::bind_persist_set(
        &editor_window,
        &gui_context
    );

    persist::bind_persist_unrecognized_setting(
        &editor_window,
        &gui_context
    );

    let gui_context_clone = Arc::clone(&gui_context);
    globals.on_image(move |path, source_path| {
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

    {
        let editor_window_weak = editor_window.as_weak();
        let gui_context = Arc::clone(&gui_context);

        globals.on_select_image(move |id| {
            let site_dir = &gui_context.context.site_dir;

            let object_dir = site_dir.join(&id.source_path);

            let file_option = FileDialog::new()
                .add_filter(supported_image_files_filter_label(), SUPPORTED_IMAGE_EXTENSIONS)
                .set_directory(&object_dir)
                .pick_file();

            if let Some(absolute_path) = file_option {
                let value = if absolute_path.starts_with(site_dir) {
                    // If the image is within the site directory, we can just pass the absolute path
                    // (gets transformed in the FromEditorExtended implementation)
                    SharedString::from(absolute_path.display().to_string())
                } else {
                    // If the image lies outside the site directory, we copy it
                    // directly into the object dir before further processing

                    let mut target_image_filename = absolute_path
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .to_string();

                    // TODO: For dirless tracks we currently use a provisional implementation that
                    // works around a non-trivial architectural limitation we face: When the user
                    // selects a cover image for a *dirless* track, there isn't yet a track
                    // directory to put it in. We cannot yet create that directory either, because
                    // this is automatically done at a later point (down the cascade
                    // persist::persist_track -> gui_context.update_track ->
                    // site_subdir.update_track). We also can't really put the image in the
                    // multitrack directory, because then it might automatically get picked up as
                    // the multitrack cover. Hence, as a less-than-ideal stop-gap, we are currently
                    // creating a companion folder to the (later created) track directory where we
                    // just store the cover image for that track. The TODO here is obviously to
                    // implement a proper solution that somehow cleanly lets us create the track
                    // directory, put in the image, update the manifest, etc. without violating the
                    // separation of concerns in our update cascade.
                    let mut target_image_path = if object_dir.is_file() {
                        let target_image_dir_stem = Path::new(&id.source_path)
                            .file_stem()
                            .unwrap()
                            .to_string_lossy();

                        let target_image_dir = object_dir
                            .parent()
                            .unwrap()
                            .join(&format!("{target_image_dir_stem} (Images)"));

                        if !target_image_dir.exists() {
                            fs::create_dir(&target_image_dir).unwrap();
                        }

                        target_image_dir.join(&target_image_filename)
                    } else {
                        object_dir.join(&target_image_filename)
                    };

                    while target_image_path.exists() {
                        target_image_filename = deduplicate_filename(&target_image_filename);
                        target_image_path.set_file_name(&target_image_filename);
                    }

                    gui_context.bypass_watcher(target_image_path.clone());

                    // TODO: Address failure case
                    fs::copy(absolute_path, &target_image_path).unwrap();

                    target_image_path.display().to_string().into()
                };

                let editor_window = editor_window_weak.unwrap();
                let editor_state = editor_window.global::<EditorState>();

                match id.object_id {
                    ObjectId::Artist => {
                        persist::persist_artist(
                            editor_state,
                            &gui_context,
                            id,
                            0,
                            value
                        )
                    }
                    ObjectId::Catalog => {
                        persist::persist_catalog(
                            editor_state,
                            &gui_context,
                            id,
                            0,
                            value
                        )
                    }
                    ObjectId::Multitrack => {
                        persist::persist_multitrack(
                            editor_state,
                            &gui_context,
                            id,
                            0,
                            value
                        )
                    }
                    ObjectId::Track => {
                        persist::persist_track(
                            editor_state,
                            &gui_context,
                            id,
                            0,
                            value
                        )
                    }
                    _ => unimplemented!()
                }
            } else {
                false
            }
        });
    }

    {
        let gui_context = Arc::clone(&gui_context);

        globals.on_select_background_image(move |source_path| {
            let site_dir = &gui_context.context.site_dir;

            let object_dir = site_dir.join(&source_path);

            let file_option = FileDialog::new()
                .add_filter(supported_image_files_filter_label(), SUPPORTED_IMAGE_EXTENSIONS)
                .set_directory(&object_dir)
                .pick_file();

            if let Some(absolute_path) = file_option {
                if absolute_path.starts_with(site_dir) {
                    // Here the selected image lies somewhere within the site
                    // directory, so we just compute the relative path to it
                    // and insert that

                    // We walk upwards from the (manifest) dir to find the first common
                    // directory with the image path, and then we build the final user
                    // path (which we write to the manifest) by concatenating the path
                    // upwards we took (e.g. "../../") with the rest of the path that
                    // leads to the image from there.
                    object_dir
                        .ancestors()
                        .enumerate()
                        .find_map(|(distance, ancestor)| {
                            if let Ok(remainder) = absolute_path.strip_prefix(ancestor) {
                                let user_path = Path::new(&"../".repeat(distance)).join(remainder);
                                Some(user_path.display().to_string().into())
                            } else {
                                None
                            }
                        })
                        .unwrap()
                } else {
                    // Here the selected image lies outside of the site
                    // directory, so we copy it directly into the directory
                    // of the current object

                    // TODO: This pattern – deduplicate in the context of
                    // copying files into a given directory – occurs in a
                    // number of places and is super verbose copy-pasta. Can
                    // we encapsulate it nicely?
                    let mut target_image_filename = absolute_path
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .to_string();

                    let mut target_image_path = object_dir.join(&target_image_filename);

                    while target_image_path.exists() {
                        target_image_filename = deduplicate_filename(&target_image_filename);
                        target_image_path.set_file_name(&target_image_filename);
                    }

                    gui_context.bypass_watcher(target_image_path.clone());

                    // TODO: Address failure case
                    fs::copy(absolute_path, target_image_path).unwrap();

                    target_image_filename.into()
                }
            } else {
                SharedString::new()
            }
        });
    }

    globals.on_preview_palette(move |dark, editor_theme_paint| {
        fn slint_color(oklch: &Oklch) -> Color {
            // Convert from our 0-100% range to slint's 0-1 range
            let l = oklch.l.0 / 100.0;

            // Convert from our 0-100% range to slint's 0-"~0.4" range¹,
            // but we only go up to 0.37 because according to a more
            // in-depth source² oklch does never exceed 0.37 in P3 or
            // sRGB.
            // (¹ https://evilmartians.com/chronicles/oklch-in-css-why-quit-rgb-hsl)
            // (² https://docs.rs/slint/latest/slint/struct.Color.html#method.from_oklch)
            let c = (oklch.c.0 / 100.0) * 0.37;

            let h = oklch.h.0;

            let a = match &oklch.a {
                Some(a) => a.0,
                None => 1.0
            };

            Color::from_oklch(l, c, h, a)
        }

        fn unpack_or_default(default: i32, number: i32) -> i32 {
            if number == -1 {
                default
            } else {
                number
            }
        }

        let accent_brightening = unpack_or_default(50, editor_theme_paint.accent_brightening) as u8;
        let base_chroma = unpack_or_default(0, editor_theme_paint.base_chroma) as u8;
        let base_hue = unpack_or_default(0, editor_theme_paint.base_hue) as u16;
        let dynamic_range = unpack_or_default(0, editor_theme_paint.dynamic_range) as u8;

        let accent_chroma = if editor_theme_paint.accent_chroma == -1 {
            None
        } else {
            Some(editor_theme_paint.accent_chroma as u8)
        };

        let accent_hue = if editor_theme_paint.accent_hue == -1 {
            None
        } else {
            Some(editor_theme_paint.accent_hue as u16)
        };

        let theme_base = if dark { ThemeBase::Dark } else { ThemeBase::Light };

        let theme_oklch = theme_base.params().compute(
            accent_brightening,
            accent_chroma,
            accent_hue,
            base_chroma,
            base_hue,
            dynamic_range
        );

        let b_acc = slint_color(&theme_oklch.b_acc);
        let b_m = slint_color(&theme_oklch.b_m);
        let b1 = slint_color(&theme_oklch.b1);
        let b2 = slint_color(&theme_oklch.b2);
        let b3 = slint_color(&theme_oklch.b3);
        let f_m = slint_color(&theme_oklch.f_m);
        let f1 = slint_color(&theme_oklch.f1);
        let f2 = slint_color(&theme_oklch.f2);
        let f3 = slint_color(&theme_oklch.f3);
        let m = slint_color(&theme_oklch.m);
        let m_acc = slint_color(&theme_oklch.m_acc);

        EditorThemePalette {
            b_acc,
            b_m,
            b1,
            b2,
            b3,
            f_m,
            f1,
            f2,
            f3,
            m,
            m_acc
        }
    });

    globals.on_open_in_file_browser({
        let gui_context_moving = Arc::clone(&gui_context);

        move |source_path| {
            let path = gui_context_moving.context.site_dir.join(source_path);

            if let Err(err) = opener::open(&path) {
                let message = format!("Could not open file browser: {err}");
                popup::spawn_from_slint_thread(&message);
            }
        }
    });

    globals.on_open_url(open_url);

    globals.on_apply_states(move |states, values| {
        let mut active_values = Vec::new();

        for (active, value) in states.iter().zip(values.iter()) {
            if active {
                active_values.push(value);
            }
        }

        active_values.join(",").into()
    });

    globals.on_get_index(move |value, values| {
        for (index, iterated_value) in values.iter().enumerate() {
            if !value.is_empty() && value == iterated_value {
                return index as i32;
            }
        }

        0
    });

    // Used for the PresetOrCustomSelection component. Given an array of
    // selected/unselected states that directly maps to the given array of
    // values, extracts those values that are selected.
    globals.on_display_selected(move |selected_states, values| {
        let mut selected_values = Vec::new();

        for (selected, value) in selected_states.iter().zip(values.iter()) {
            if selected {
                selected_values.push(value);
            }
        }

        selected_values.join(", ").into()
    });

    // Used for the PresetOrCustomSelection component. If the value is found
    // in preset_values its index is returned. If there is a value that
    // corresponds to no preset we return the index of the "custom/no preset"
    // option, i.e. that whose value is "". If there is no value we just fall
    // back to the first item in the presets.
    globals.on_preset_or_custom_index(move |value, preset_values| {
        if value.is_empty() {
            0
        } else {
            for (index, preset_value) in preset_values.iter().enumerate() {
                if preset_value == value {
                    return index as i32;
                }
            }

            for (index, preset_value) in preset_values.iter().enumerate() {
                if preset_value == "" {
                    return index as i32;
                }
            }

            unreachable!()
        }
    });

    globals.on_get_states(move |value, values| {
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

    globals.on_deserialize_attributes(move |string| {
        let mut attributes = Vec::new();

        if !string.is_empty() {
            let mut split_iter = string.split('\n').peekable();

            while split_iter.peek().is_some() {
                let key = split_iter.next().unwrap().into();
                let value = split_iter.next().unwrap().into();

                let attribute = AttributeData {
                    key,
                    value
                };

                attributes.push(attribute);
            }
        }

        // If there are no attributes yet, we add an empty one for the user to
        // fill out right away
        if attributes.is_empty() {
            let attribute = AttributeData {
                key: SharedString::new(),
                value: SharedString::new()
            };

            attributes.push(attribute);
        }

        ModelRc::from(Rc::new(VecModel::from(attributes)))
    });

    globals.on_extend_attributes(move |attributes| {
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

    globals.on_serialize_attributes(move |attributes| {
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

    // ItemsField-related globals

    globals.on_deserialize_items(move |string| {
        let mut items = Vec::new();

        for line in string.split('\n') {
            items.push(SharedString::from(line));
        }

        if items.is_empty() {
            items.push(SharedString::new());
        }

        ModelRc::from(Rc::new(VecModel::from(items)))
    });

    globals.on_extend_items(move |items| {
        let mut extended_items = items
            .iter()
            .collect::<Vec<_>>();

        extended_items.push(SharedString::new());

        ModelRc::from(Rc::new(VecModel::from(extended_items)))
    });

    globals.on_serialize_items(move |items| {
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

    // end ItemsField-related

    globals.on_split_lines(move |values| {
        values
            .iter()
            .map(|shared_string| shared_string.to_string())
            .collect::<Vec<_>>()
            .join("\n")
            .into()
    });

    globals.on_unsplit_lines(move |value| {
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

    let download_formats_data = LabelsAndValues::from_download_formats();
    globals.set_download_formats(download_formats_data);

    let feed_types_data = LabelsAndValues::from_feed_types();
    globals.set_feed_types(feed_types_data);

    let site_languages_data = LabelsAndValues::from_faircamp_translations();
    globals.set_site_languages(site_languages_data);

    // Bind de/serialization callbacks in editor

    editor_serde::bind(&editor_window);

    // Bind dispatch_shift_tab/dispatch_tab handlers for synthetically
    // triggering focus moves (used by the navigation to alias Arrow Down/Up
    // as Tab/Shift+Tab respectively).

    bind_dispatch(&editor_window);

    // Bind on_*_toggle_folding handler that is called when the user
    // folds/unfolds things in the navigation sidebar

    bind_flat_navigation_toggle_folding(&editor_window);
    bind_tree_navigation_toggle_folding(&editor_window);

    // Bind on_view handler that is called when we navigate (e.g.) through the
    // site tree

    bind_view(&editor_window, &gui_context);
    bind_view_dashboard(&editor_window, &gui_context);

    // Set up various handlers

    mappings::bind(&editor_window);

    bind_add_tracks_from_audio_files(
        &editor_actions,
        &editor_window,
        &gui_context
    );

    bind_build(&editor_window, &gui_context);
    bind_create_artist(&editor_actions, &gui_context);
    bind_create_catalog(&editor_actions, &gui_context);
    bind_create_multitrack(&editor_actions, &gui_context);

    bind_create_release_from_audio_files(
        &editor_actions,
        &editor_window,
        &gui_context
    );

    bind_create_release_from_directory(
        &editor_actions,
        &editor_window,
        &gui_context
    );

    bind_create_track(&editor_actions, &gui_context);
    bind_delete(&editor_actions, &gui_context);
    bind_preprocess(&editor_window, &gui_context);
    bind_show_about(&editor_actions, &gui_context);

    editor_actions.on_cancel_build({
        let gui_context = Arc::clone(&gui_context);

        move || {
            gui_context.processing.cancel();
        }
    });

    editor_actions.on_preview_last_build({
        let gui_context = Arc::clone(&gui_context);

        move || {
            preview(&gui_context);
        }
    });

    let editor_window_weak = editor_window.as_weak();
    globals.on_update_log(move || {
        let received = reporter_receiver.receive();

        if let Some(new_messages) = received {
            let editor_window = editor_window_weak.unwrap();
            let editor_state = editor_window.global::<EditorState>();

            let log = editor_state.get_log();

            let mut new_log = log
                .iter()
                .collect::<Vec<_>>();

            for message in new_messages {
                let text = (&message.text).into();
                let timestamp = message.timestamp.format("%H:%M").to_string().into();

                let category = match message.category {
                    ProcessingMessageCategory::ArchiveProcessing => {
                        SharedString::from("Archive processing")
                    }
                    ProcessingMessageCategory::AudioAnalysis => {
                        SharedString::from("Audio analysis")
                    }
                    ProcessingMessageCategory::AudioProcessing => {
                        SharedString::from("Audio processing")
                    }
                    ProcessingMessageCategory::Cache => {
                        SharedString::from("Cache")
                    }
                    ProcessingMessageCategory::ImageGeneration => {
                        SharedString::from("Image generation")
                    }
                    ProcessingMessageCategory::ImageProcessing => {
                        SharedString::from("Image processing")
                    }
                    ProcessingMessageCategory::Warning => {
                        SharedString::from("Warning")
                    }
                };

                let log_line = LogLineData {
                    category,
                    text,
                    timestamp
                };

                new_log.push(log_line);
            }

            editor_state.set_log(ModelRc::from(Rc::new(VecModel::from(new_log))));

            let offset = if reporter_receiver.messages.len() > 5 {
                reporter_receiver.messages.len() - 5
            } else {
                0
            };

            let computations = reporter_receiver.messages
                .iter()
                .skip(offset)
                .map(|message| SharedString::from(&message.text))
                .collect::<Vec<_>>();

            editor_state.set_computations(ModelRc::from(Rc::new(VecModel::from(computations))));
        }
    });

    let editor_config = gui_context.editor_config.clone();
    let editor_window_weak = editor_window.as_weak();
    editor_actions.on_set_navigation_mode(move |navigation_mode| {
        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        editor_config.lock().unwrap().set_navigation_mode(navigation_mode);
        editor_state.set_navigation_mode(navigation_mode);
    });

    // Bind decrease/increase/reset font size actions

    bind_font_size_callbacks(&editor_window, &gui_context);

    {
        let editor_config = gui_context.editor_config.lock().unwrap();

        let font_size = match editor_config.font_size() {
            Some(font_size) => *font_size as f32,
            None => 0.0
        };

        editor_state.set_font_size(font_size);
        editor_state.set_navigation_mode(editor_config.navigation_mode().into());
    }

    let dashboard_data = DashboardData::from(&gui_context, &*site);

    editor_state.set_dashboard(dashboard_data);
    editor_state.set_active_view(ViewType::Dashboard);
    editor_state.set_mode(EditorMode::Edit);
}
