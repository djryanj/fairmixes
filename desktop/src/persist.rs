// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex};

use indoc::formatdoc;
use slint::{
    ComponentHandle,
    SharedString
};

use faircamp_core::{
    Artist,
    Cache,
    Catalog,
    Context,
    Multitrack,
    Scoping,
    Setting,
    Site,
    SiteGroup,
    SourcePath,
    Track,
    TrackGroup,
    UpdateError
};
use faircamp_util::ffs;

use crate::{
    ArtistData,
    CatalogData,
    ContextId,
    EditorState,
    EditorWindow,
    FromEditor,
    FromEditorExtended,
    Globals,
    GuiContext,
    Id,
    MultitrackData,
    ObjectId,
    SettingId,
    SiteData,
    SiteGroupData,
    TrackData,
    TrackGroupData
};
use crate::navigation_data;
use crate::popup;

fn filesystem_error(error: ffs::Error, manifest_type: &str) {
    let message = formatdoc!("
        The {manifest_type} manifest could not be updated due to a filesystem error:
        {error}

        This problem can occur if you manually move the site directory around
        on disk, disconnect the storage medium it is on, lose connection to the
        network storage it is on, etc. In general it is recommended to close
        and reopen the Faircamp editor now to ensure/restore a stable
        application state.
    ");

    popup::spawn_from_slint_thread(&message);
}

fn invalid_manifest_error(manifest_type: &str) {
    let message = formatdoc!("
        The {manifest_type} manifest contains a syntax error and can not
        be programmatically updated until this is resolved
        (your change was not saved).
    ");

    popup::spawn_from_slint_thread(&message);
}

fn not_found_error(manifest_type: &str, source_path: &str) {
    let message = formatdoc!("
        The {manifest_type} manifest was not found at its previous location in the
        site directory ({source_path}), therefore it could not be updated
        (your change was not saved).
    ");

    popup::spawn_from_slint_thread(&message);
}

pub fn bind_persist_manifest(
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext>
) {
    let gui_context = Arc::clone(&gui_context);

    let editor_window_weak = editor_window.as_weak();

    editor_window.global::<Globals>().on_persist_manifest(move |
        content,
        object_id,
        source_path_shared
    | {
        let editor_window = editor_window_weak.unwrap();

        let context = &gui_context.context;
        let editor_state = editor_window.global::<EditorState>();
        let source_path = SourcePath::new(source_path_shared.to_string());

        match object_id {
            ObjectId::Artist => {
                let mut mutation = |artist_mut: &mut Artist| {
                    artist_mut.update_manifest_in_memory(
                        &gui_context.cache,
                        content.to_string(),
                        &gui_context.context
                    );

                    Ok(())
                };

                match gui_context.update_artist(&mut mutation, &source_path) {
                    Ok(artist) => {
                        let site = gui_context.site_ref();

                        let artist_data = ArtistData::from(&*artist);
                        let navigation_data = navigation_data(context, &site);

                        editor_state.set_artist(artist_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = artist.write_manifest_to_disk(context) {
                            filesystem_error(error, "artist");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "artist"),
                            UpdateError::InvalidManifest => invalid_manifest_error("artist"),
                            UpdateError::NotFound => not_found_error("artist", &source_path_shared)
                        }

                        return false;
                    }
                }
            }
            ObjectId::Catalog => {
                let mut mutation = |catalog_mut: &mut Catalog| {
                    catalog_mut.update_manifest_in_memory(
                        &gui_context.cache,
                        content.to_string(),
                        &gui_context.context
                    );

                    Ok(())
                };

                match gui_context.update_catalog(&mut mutation, &source_path) {
                    Ok(catalog) => {
                        let site = gui_context.site_ref();

                        let catalog_data = CatalogData::from(&*catalog);
                        let navigation_data = navigation_data(context, &site);

                        editor_state.set_catalog(catalog_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = catalog.write_manifest_to_disk(context) {
                            filesystem_error(error, "catalog");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "catalog"),
                            UpdateError::InvalidManifest => invalid_manifest_error("catalog"),
                            UpdateError::NotFound => not_found_error("catalog", &source_path_shared)
                        }

                        return false;
                    }
                }
            }
            ObjectId::Multitrack => {
                let mut mutation = |multitrack_mut: &mut Multitrack| {
                    multitrack_mut.update_manifest_in_memory(
                        &gui_context.cache,
                        content.to_string(),
                        &gui_context.context
                    );

                    Ok(())
                };

                match gui_context.update_multitrack(&mut mutation, &source_path) {
                    Ok(multitrack) => {
                        let site = gui_context.site_ref();

                        let multitrack_data = MultitrackData::from(&*multitrack, &site);
                        let navigation_data = navigation_data(context, &site);

                        editor_state.set_multitrack(multitrack_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = multitrack.write_manifest_to_disk(context) {
                            filesystem_error(error, "multitrack");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "multitrack"),
                            UpdateError::InvalidManifest => invalid_manifest_error("multitrack"),
                            UpdateError::NotFound => not_found_error("multitrack", &source_path_shared)
                        }

                        return false;
                    }
                }
            }
            ObjectId::Site => {
                let mut mutation = |site_mut: &mut Site| {
                    site_mut.update_manifest_in_memory(
                        &gui_context.cache,
                        content.to_string(),
                        &gui_context.context
                    );

                    Ok(())
                };

                match gui_context.update_site(&mut mutation) {
                    Ok(site) => {
                        let navigation_data = navigation_data(context, &site);
                        let site_data = SiteData::from(&gui_context.context, &*site);

                        editor_state.set_site(site_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = site.write_manifest_to_disk(context) {
                            filesystem_error(error, "site");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "site"),
                            UpdateError::InvalidManifest => invalid_manifest_error("site"),
                            UpdateError::NotFound => unreachable!()
                        }

                        return false;
                    }
                }
            }
            ObjectId::SiteGroup => {
                let mut mutation = |site_group_mut: &mut SiteGroup| {
                    site_group_mut.update_manifest_in_memory(
                        &gui_context.cache,
                        content.to_string(),
                        &gui_context.context
                    );

                    Ok(())
                };

                match gui_context.update_site_group(&mut mutation, &source_path) {
                    Ok(site_group) => {
                        let site = gui_context.site_ref();

                        let navigation_data = navigation_data(context, &site);
                        let site_group_data = SiteGroupData::from(&*site_group);

                        editor_state.set_site_group(site_group_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = site_group.write_manifest_to_disk(context) {
                            filesystem_error(error, "defaults");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "defaults"),
                            UpdateError::InvalidManifest => invalid_manifest_error("defaults"),
                            UpdateError::NotFound => not_found_error("defaults", &source_path_shared)
                        }

                        return false;
                    }
                }
            }
            ObjectId::Track => {
                let mut mutation = |track_mut: &mut Track| {
                    track_mut.update_manifest_in_memory(
                        &gui_context.cache,
                        content.to_string(),
                        &gui_context.context
                    );

                    Ok(())
                };

                // TODO: If the track needs to be upgraded from dirless to dir-contained
                // during the update, the active_source_path will need to also be updated
                // to reflect that

                match gui_context.update_track(&mut mutation, &source_path) {
                    Ok(track) => {
                        let site = gui_context.site_ref();

                        let navigation_data = navigation_data(context, &site);
                        let track_data = TrackData::from(&*track);

                        editor_state.set_track(track_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = track.write_manifest_to_disk(context) {
                            filesystem_error(error, "track");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "track"),
                            UpdateError::InvalidManifest => invalid_manifest_error("track"),
                            UpdateError::NotFound => not_found_error("track", &source_path_shared)
                        }

                        return false;
                    }
                }
            }
            ObjectId::TrackGroup => {
                let mut mutation = |track_group_mut: &mut TrackGroup| {
                    track_group_mut.update_manifest_in_memory(
                        &gui_context.cache,
                        content.to_string(),
                        &gui_context.context
                    );

                    Ok(())
                };

                match gui_context.update_track_group(&mut mutation, &source_path) {
                    Ok(track_group) => {
                        let site = gui_context.site_ref();

                        let navigation_data = navigation_data(context, &site);
                        let track_group_data = TrackGroupData::from(&*track_group);

                        editor_state.set_track_group(track_group_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = track_group.write_manifest_to_disk(context) {
                            filesystem_error(error, "defaults");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "defaults"),
                            UpdateError::InvalidManifest => invalid_manifest_error("defaults"),
                            UpdateError::NotFound => not_found_error("defaults", &source_path_shared)
                        }

                        return false;
                    }
                }
            }
        }

        editor_window.invoke_notify_saved();

        true
    });
}

pub fn bind_persist_set(
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext>
) {
    let gui_context = Arc::clone(gui_context);
    let editor_window_weak = editor_window.as_weak();

    editor_window.global::<Globals>().on_persist_set(move |id, index, value| {
        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        match id.object_id {
            ObjectId::Artist => {
                persist_artist(
                    editor_state,
                    &gui_context,
                    id,
                    index,
                    value
                )
            }
            ObjectId::Catalog => {
                persist_catalog(
                    editor_state,
                    &gui_context,
                    id,
                    index,
                    value
                )
            }
            ObjectId::Multitrack => {
                persist_multitrack(
                    editor_state,
                    &gui_context,
                    id,
                    index,
                    value
                )
            }
            ObjectId::Site => {
                persist_site(
                    editor_state,
                    &gui_context,
                    id,
                    index,
                    value
                )
            }
            ObjectId::SiteGroup => {
                persist_site_group(
                    editor_state,
                    &gui_context,
                    id,
                    index,
                    value
                )
            },
            ObjectId::Track => {
                persist_track(
                    editor_state,
                    &gui_context,
                    id,
                    index,
                    value
                )
            }
            ObjectId::TrackGroup => {
                persist_track_group(
                    editor_state,
                    &gui_context,
                    id,
                    index,
                    value
                )
            }
        }
    });
}

pub fn bind_persist_unrecognized_setting(
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext>
) {
    let gui_context = Arc::clone(&gui_context);

    let editor_window_weak = editor_window.as_weak();

    editor_window.global::<Globals>().on_persist_unrecognized_setting(move |
        content,
        index,
        object_id,
        source_path_shared
    | {
        let editor_window = editor_window_weak.unwrap();

        let context = &gui_context.context;
        let editor_state = editor_window.global::<EditorState>();
        let index = index as usize;
        let source_path = SourcePath::new(source_path_shared.to_string());

        match object_id {
            ObjectId::Artist => {
                let mut mutation = |artist_mut: &mut Artist| {
                    artist_mut.update_unrecognized_setting(
                        &gui_context.cache,
                        &content,
                        context,
                        index
                    );

                    Ok(())
                };

                match gui_context.update_artist(&mut mutation, &source_path) {
                    Ok(artist) => {
                        let site = gui_context.site_ref();

                        let artist_data = ArtistData::from(&*artist);
                        let navigation_data = navigation_data(context, &site);

                        editor_state.set_artist(artist_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = artist.write_manifest_to_disk(context) {
                            filesystem_error(error, "artist");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "artist"),
                            UpdateError::InvalidManifest => invalid_manifest_error("artist"),
                            UpdateError::NotFound => not_found_error("artist", &source_path_shared)
                        }

                        return false;
                    }
                }
            }
            ObjectId::Catalog => {
                let mut mutation = |catalog_mut: &mut Catalog| {
                    catalog_mut.update_unrecognized_setting(
                        &gui_context.cache,
                        &content,
                        context,
                        index
                    );

                    Ok(())
                };

                match gui_context.update_catalog(&mut mutation, &source_path) {
                    Ok(catalog) => {
                        let site = gui_context.site_ref();

                        let catalog_data = CatalogData::from(&*catalog);
                        let navigation_data = navigation_data(context, &site);

                        editor_state.set_catalog(catalog_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = catalog.write_manifest_to_disk(context) {
                            filesystem_error(error, "catalog");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "catalog"),
                            UpdateError::InvalidManifest => invalid_manifest_error("catalog"),
                            UpdateError::NotFound => not_found_error("catalog", &source_path_shared)
                        }

                        return false;
                    }
                }
            }
            ObjectId::Multitrack => {
                let mut mutation = |multitrack_mut: &mut Multitrack| {
                    multitrack_mut.update_unrecognized_setting(
                        &gui_context.cache,
                        &content,
                        context,
                        index
                    );

                    Ok(())
                };

                match gui_context.update_multitrack(&mut mutation, &source_path) {
                    Ok(multitrack) => {
                        let site = gui_context.site_ref();

                        let multitrack_data = MultitrackData::from(&*multitrack, &site);
                        let navigation_data = navigation_data(context, &site);

                        editor_state.set_multitrack(multitrack_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = multitrack.write_manifest_to_disk(context) {
                            filesystem_error(error, "multitrack");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "multitrack"),
                            UpdateError::InvalidManifest => invalid_manifest_error("multitrack"),
                            UpdateError::NotFound => not_found_error("multitrack", &source_path_shared)
                        }

                        return false;
                    }
                }
            }
            ObjectId::Site => {
                let mut mutation = |site_mut: &mut Site| {
                    site_mut.update_unrecognized_setting(
                        &gui_context.cache,
                        &content,
                        context,
                        index
                    );

                    Ok(())
                };

                match gui_context.update_site(&mut mutation) {
                    Ok(site) => {
                        let navigation_data = navigation_data(context, &site);
                        let site_data = SiteData::from(&gui_context.context, &*site);

                        editor_state.set_site(site_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = site.write_manifest_to_disk(context) {
                            filesystem_error(error, "site");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "site"),
                            UpdateError::InvalidManifest => invalid_manifest_error("site"),
                            UpdateError::NotFound => unreachable!()
                        }

                        return false;
                    }
                }
            }
            ObjectId::SiteGroup => {
                let mut mutation = |site_group_mut: &mut SiteGroup| {
                    site_group_mut.update_unrecognized_setting(
                        &gui_context.cache,
                        &content,
                        context,
                        index
                    );

                    Ok(())
                };

                match gui_context.update_site_group(&mut mutation, &source_path) {
                    Ok(site_group) => {
                        let site = gui_context.site_ref();

                        let navigation_data = navigation_data(context, &site);
                        let site_group_data = SiteGroupData::from(&*site_group);

                        editor_state.set_site_group(site_group_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = site_group.write_manifest_to_disk(context) {
                            filesystem_error(error, "defaults");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "defaults"),
                            UpdateError::InvalidManifest => invalid_manifest_error("defaults"),
                            UpdateError::NotFound => not_found_error("defaults", &source_path_shared)
                        }

                        return false;
                    }
                }
            }
            ObjectId::Track => {
                let mut mutation = |track_mut: &mut Track| {
                    track_mut.update_unrecognized_setting(
                        &gui_context.cache,
                        &content,
                        context,
                        index
                    );

                    Ok(())
                };

                // TODO: If the track needs to be upgraded from dirless to dir-contained
                // during the update, the active_source_path will need to also be updated
                // to reflect that

                match gui_context.update_track(&mut mutation, &source_path) {
                    Ok(track) => {
                        let site = gui_context.site_ref();

                        let navigation_data = navigation_data(context, &site);
                        let track_data = TrackData::from(&*track);

                        editor_state.set_track(track_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = track.write_manifest_to_disk(context) {
                            filesystem_error(error, "track");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "track"),
                            UpdateError::InvalidManifest => invalid_manifest_error("track"),
                            UpdateError::NotFound => not_found_error("track", &source_path_shared)
                        }

                        return false;
                    }
                }
            }
            ObjectId::TrackGroup => {
                let mut mutation = |track_group_mut: &mut TrackGroup| {
                    track_group_mut.update_unrecognized_setting(
                        &gui_context.cache,
                        &content,
                        context,
                        index
                    );

                    Ok(())
                };

                match gui_context.update_track_group(&mut mutation, &source_path) {
                    Ok(track_group) => {
                        let site = gui_context.site_ref();

                        let navigation_data = navigation_data(context, &site);
                        let track_group_data = TrackGroupData::from(&*track_group);

                        editor_state.set_track_group(track_group_data);
                        editor_state.set_navigation(navigation_data);

                        if let Err(error) = track_group.write_manifest_to_disk(context) {
                            filesystem_error(error, "defaults");
                            return false;
                        }
                    }
                    Err(err) => {
                        match err {
                            UpdateError::FilesystemError(error) => filesystem_error(error, "defaults"),
                            UpdateError::InvalidManifest => invalid_manifest_error("defaults"),
                            UpdateError::NotFound => not_found_error("defaults", &source_path_shared)
                        }

                        return false;
                    }
                }
            }
        }

        editor_window.invoke_notify_saved();

        true
    });
}

pub fn persist_artist(
    editor_state: EditorState,
    gui_context: &Arc<GuiContext>,
    id: Id,
    index: i32,
    value: SharedString
) -> bool {
    let context = &gui_context.context;

    let mut mutation = |artist_mut: &mut Artist| {
        match id.context_id {
            ContextId::ArtistSettings => {
                let artist_settings = &mut artist_mut.manifest.settings;

                match id.setting_id {
                    SettingId::Aliases => persist_value(index, &mut artist_settings.aliases, &value),
                    SettingId::CopyLink => persist_value(index, &mut artist_settings.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut artist_settings.discoverable, &value),
                    SettingId::ExternalPage => persist_value(index, &mut artist_settings.external_page, &value),
                    SettingId::FalseAliases => persist_value(index, &mut artist_settings.false_aliases, &value),
                    SettingId::Feeds => persist_value(index, &mut artist_settings.feeds, &value),
                    SettingId::Homepage => persist_value(index, &mut artist_settings.homepage, &value),
                    SettingId::Image => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut artist_settings.image,
                            &artist_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ImageDescription => persist_value(index, &mut artist_settings.image_description, &value),
                    SettingId::Links => persist_value(index, &mut artist_settings.links, &value),
                    SettingId::LocalPage => persist_value(index, &mut artist_settings.local_page, &value),
                    SettingId::M3u => persist_value(index, &mut artist_settings.m3u, &value),
                    SettingId::More => persist_value(index, &mut artist_settings.more, &value),
                    SettingId::MoreLabel => persist_value(index, &mut artist_settings.more_label, &value),
                    SettingId::Name => persist_value(index, &mut artist_settings.name, &value),
                    SettingId::Offline => persist_value(index, &mut artist_settings.offline, &value),
                    SettingId::Permalink => persist_value(index, &mut artist_settings.permalink, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut artist_settings.platform_integration, &value),
                    SettingId::PodcastCategories => persist_value(index, &mut artist_settings.podcast.categories, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut artist_settings.podcast.explicit, &value),
                    SettingId::Published => persist_value(index, &mut artist_settings.published, &value),
                    SettingId::Synopsis => persist_value(index, &mut artist_settings.synopsis, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut artist_settings.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut artist_settings.theme.dark,
                            &artist_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut artist_settings.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut artist_settings.theme.light,
                            &artist_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut artist_settings.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut artist_settings.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut artist_settings.theme.waveforms, &value),
                    SettingId::Unlisted => persist_value(index, &mut artist_settings.unlisted, &value),
                    SettingId::Updated => persist_value(index, &mut artist_settings.updated, &value),
                    _ => unimplemented!()
                }
            }
            _ => unimplemented!()
        }

        artist_mut.regenerate_manifest_in_memory()
    };

    match gui_context.update_artist(&mut mutation, &id.source_path()) {
        Ok(artist) => {
            let site = gui_context.site_ref();

            let artist_data = ArtistData::from(&*artist);
            let navigation_data = navigation_data(context, &site);

            editor_state.set_artist(artist_data);
            editor_state.set_navigation(navigation_data);

            if let Err(error) = artist.write_manifest_to_disk(context) {
                filesystem_error(error, "artist");
                return false;
            }
        }
        Err(err) => {
            match err {
                UpdateError::FilesystemError(error) => filesystem_error(error, "artist"),
                UpdateError::InvalidManifest => invalid_manifest_error("artist"),
                UpdateError::NotFound => not_found_error("artist", &id.source_path)
            }

            return false;
        }
    }

    true
}

pub fn persist_catalog(
    editor_state: EditorState,
    gui_context: &Arc<GuiContext>,
    id: Id,
    index: i32,
    value: SharedString
) -> bool {
    let context = &gui_context.context;

    let mut mutation = |catalog_mut: &mut Catalog| {
        match id.context_id {
            ContextId::CatalogSettings => {
                let catalog_settings = &mut catalog_mut.manifest.settings;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut catalog_settings.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut catalog_settings.discoverable, &value),
                    SettingId::ExternalPage => persist_value(index, &mut catalog_settings.external_page, &value),
                    SettingId::Feeds => persist_value(index, &mut catalog_settings.feeds, &value),
                    SettingId::Homepage => persist_value(index, &mut catalog_settings.homepage, &value),
                    SettingId::Image => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut catalog_settings.image,
                            &catalog_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ImageDescription => persist_value(index, &mut catalog_settings.image_description, &value),
                    SettingId::Links => persist_value(index, &mut catalog_settings.links, &value),
                    SettingId::LocalPage => persist_value(index, &mut catalog_settings.local_page, &value),
                    SettingId::M3u => persist_value(index, &mut catalog_settings.m3u, &value),
                    SettingId::More => persist_value(index, &mut catalog_settings.more, &value),
                    SettingId::MoreLabel => persist_value(index, &mut catalog_settings.more_label, &value),
                    SettingId::Offline => persist_value(index, &mut catalog_settings.offline, &value),
                    SettingId::Permalink => persist_value(index, &mut catalog_settings.permalink, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut catalog_settings.platform_integration, &value),
                    SettingId::PodcastCategories => persist_value(index, &mut catalog_settings.podcast.categories, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut catalog_settings.podcast.explicit, &value),
                    SettingId::Published => persist_value(index, &mut catalog_settings.published, &value),
                    SettingId::Synopsis => persist_value(index, &mut catalog_settings.synopsis, &value),
                    SettingId::Title => persist_value(index, &mut catalog_settings.title, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut catalog_settings.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut catalog_settings.theme.dark,
                            &catalog_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut catalog_settings.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut catalog_settings.theme.light,
                            &catalog_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut catalog_settings.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut catalog_settings.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut catalog_settings.theme.waveforms, &value),
                    SettingId::Unlisted => persist_value(index, &mut catalog_settings.unlisted, &value),
                    SettingId::Updated => persist_value(index, &mut catalog_settings.updated, &value),
                    _ => unimplemented!()
                }
            }
            _ => unimplemented!()
        }

        catalog_mut.regenerate_manifest_in_memory()
    };

    match gui_context.update_catalog(&mut mutation, &id.source_path()) {
        Ok(catalog) => {
            let site = gui_context.site_ref();

            let catalog_data = CatalogData::from(&*catalog);
            let navigation_data = navigation_data(context, &site);

            editor_state.set_catalog(catalog_data);
            editor_state.set_navigation(navigation_data);

            if let Err(error) = catalog.write_manifest_to_disk(context) {
                filesystem_error(error, "catalog");
                return false;
            }
        }
        Err(err) => {
            match err {
                UpdateError::FilesystemError(error) => filesystem_error(error, "catalog"),
                UpdateError::InvalidManifest => invalid_manifest_error("catalog"),
                UpdateError::NotFound => not_found_error("catalog", &id.source_path)
            }

            return false;
        }
    }

    true
}

pub fn persist_multitrack(
    editor_state: EditorState,
    gui_context: &Arc<GuiContext>,
    id: Id,
    index: i32,
    value: SharedString
) -> bool {
    let context = &gui_context.context;

    let mut mutation = |multitrack_mut: &mut Multitrack| {
        match id.context_id {
            ContextId::MultitrackSettings => {
                let multitrack_settings = &mut multitrack_mut.manifest.settings.multitrack;

                match id.setting_id {
                    SettingId::Artists => persist_value(index, &mut multitrack_settings.artists, &value),
                    SettingId::CopyLink => persist_value(index, &mut multitrack_settings.copy_link, &value),
                    SettingId::Cover => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut multitrack_settings.cover,
                            &multitrack_mut.source_path,
                            &value
                        )
                    }
                    SettingId::CoverDescription => persist_value(index, &mut multitrack_settings.cover_description, &value),
                    SettingId::Discoverable => persist_value(index, &mut multitrack_settings.discoverable, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut multitrack_settings.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut multitrack_settings.download_codes, &value),
                    SettingId::DownloadFormats => persist_value(index, &mut multitrack_settings.download_formats, &value),
                    SettingId::DownloadLinks => persist_value(index, &mut multitrack_settings.download_links, &value),
                    SettingId::Embedding => persist_value(index, &mut multitrack_settings.embedding, &value),
                    SettingId::ExternalPage => persist_value(index, &mut multitrack_settings.external_page, &value),
                    SettingId::ExtraDownloads => persist_value(index, &mut multitrack_settings.extra_downloads, &value),
                    SettingId::ExtrasLabel => persist_value(index, &mut multitrack_settings.extras_label, &value),
                    SettingId::Feeds => persist_value(index, &mut multitrack_settings.feeds, &value),
                    SettingId::Homepage => persist_value(index, &mut multitrack_settings.homepage, &value),
                    SettingId::Links => persist_value(index, &mut multitrack_settings.links, &value),
                    SettingId::LocalPage => persist_value(index, &mut multitrack_settings.local_page, &value),
                    SettingId::M3u => persist_value(index, &mut multitrack_settings.m3u, &value),
                    SettingId::More => persist_value(index, &mut multitrack_settings.more, &value),
                    SettingId::MoreLabel => persist_value(index, &mut multitrack_settings.more_label, &value),
                    SettingId::Offline => persist_value(index, &mut multitrack_settings.offline, &value),
                    SettingId::Order => persist_value(index, &mut multitrack_settings.order, &value),
                    SettingId::Permalink => persist_value(index, &mut multitrack_settings.permalink, &value),
                    SettingId::PaymentInfo => persist_value(index, &mut multitrack_settings.payment_info, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut multitrack_settings.platform_integration, &value),
                    SettingId::PodcastCategories => persist_value(index, &mut multitrack_settings.podcast.categories, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut multitrack_settings.podcast.explicit, &value),
                    SettingId::Presentation => persist_value(index, &mut multitrack_settings.presentation, &value),
                    SettingId::Price => persist_value(index, &mut multitrack_settings.price, &value),
                    SettingId::Published => persist_value(index, &mut multitrack_settings.published, &value),
                    SettingId::Released => persist_value(index, &mut multitrack_settings.released, &value),
                    SettingId::Synopsis => persist_value(index, &mut multitrack_settings.synopsis, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut multitrack_settings.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut multitrack_settings.theme.dark,
                            &multitrack_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut multitrack_settings.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut multitrack_settings.theme.light,
                            &multitrack_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut multitrack_settings.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut multitrack_settings.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut multitrack_settings.theme.waveforms, &value),
                    SettingId::Title => persist_value(index, &mut multitrack_settings.title, &value),
                    SettingId::Unlisted => persist_value(index, &mut multitrack_settings.unlisted, &value),
                    SettingId::UnlockInfo => persist_value(index, &mut multitrack_settings.unlock_info, &value),
                    SettingId::Updated => persist_value(index, &mut multitrack_settings.updated, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::TrackDefaults => {
                let track_defaults = &mut multitrack_mut.manifest.settings.track;

                match id.setting_id {
                    SettingId::Artists => persist_value(index, &mut track_defaults.artists, &value),
                    SettingId::CopyLink => persist_value(index, &mut track_defaults.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut track_defaults.discoverable, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut track_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut track_defaults.download_codes, &value),
                    SettingId::DownloadFormats => persist_value(index, &mut track_defaults.download_formats, &value),
                    SettingId::DownloadLinks => persist_value(index, &mut track_defaults.download_links, &value),
                    SettingId::Embedding => persist_value(index, &mut track_defaults.embedding, &value),
                    SettingId::ExtraDownloads => persist_value(index, &mut track_defaults.extra_downloads, &value),
                    SettingId::ExtrasLabel => persist_value(index, &mut track_defaults.extras_label, &value),
                    SettingId::LocalPage => persist_value(index, &mut track_defaults.local_page, &value),
                    SettingId::MoreLabel => persist_value(index, &mut track_defaults.more_label, &value),
                    SettingId::Numbering => persist_value(index, &mut track_defaults.numbering, &value),
                    SettingId::PaymentInfo => persist_value(index, &mut track_defaults.payment_info, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut track_defaults.platform_integration, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut track_defaults.podcast_explicit, &value),
                    SettingId::Price => persist_value(index, &mut track_defaults.price, &value),
                    SettingId::Streamable => persist_value(index, &mut track_defaults.streamable, &value),
                    SettingId::SpeedControls => persist_value(index, &mut track_defaults.speed_controls, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut track_defaults.streaming_quality, &value),
                    SettingId::TagsAlbum => persist_value(index, &mut track_defaults.tags.album, &value),
                    SettingId::TagsAlbumArtist => persist_value(index, &mut track_defaults.tags.album_artist, &value),
                    SettingId::TagsArtist => persist_value(index, &mut track_defaults.tags.artist, &value),
                    SettingId::TagsImage => persist_value(index, &mut track_defaults.tags.image, &value),
                    SettingId::TagsMode => persist_value(index, &mut track_defaults.tags.mode, &value),
                    SettingId::TagsTitle => persist_value(index, &mut track_defaults.tags.title, &value),
                    SettingId::TagsTrack => persist_value(index, &mut track_defaults.tags.track, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut track_defaults.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut track_defaults.theme.dark,
                            &multitrack_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut track_defaults.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut track_defaults.theme.light,
                            &multitrack_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut track_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut track_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut track_defaults.theme.waveforms, &value),
                    SettingId::UnlockInfo => persist_value(index, &mut track_defaults.unlock_info, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::UniversalSettings => {
                let universal_settings = &mut multitrack_mut.manifest.settings.universal;

                match id.setting_id {
                    SettingId::Artists => persist_value(index, &mut universal_settings.artists, &value),
                    SettingId::CopyLink => persist_value(index, &mut universal_settings.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut universal_settings.discoverable, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut universal_settings.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut universal_settings.download_codes, &value),
                    SettingId::DownloadFormats => persist_value(index, &mut universal_settings.download_formats, &value),
                    SettingId::DownloadLinks => persist_value(index, &mut universal_settings.download_links, &value),
                    SettingId::Embedding => persist_value(index, &mut universal_settings.embedding, &value),
                    SettingId::ExtraDownloads => persist_value(index, &mut universal_settings.extra_downloads, &value),
                    SettingId::ExtrasLabel => persist_value(index, &mut universal_settings.extras_label, &value),
                    SettingId::Feeds => persist_value(index, &mut universal_settings.feeds, &value),
                    SettingId::LocalPage => persist_value(index, &mut universal_settings.local_page, &value),
                    SettingId::M3u => persist_value(index, &mut universal_settings.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut universal_settings.more_label, &value),
                    SettingId::PaymentInfo => persist_value(index, &mut universal_settings.payment_info, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut universal_settings.platform_integration, &value),
                    SettingId::PodcastCategories => persist_value(index, &mut universal_settings.podcast.categories, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut universal_settings.podcast.explicit, &value),
                    SettingId::Price => persist_value(index, &mut universal_settings.price, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut universal_settings.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut universal_settings.theme.dark,
                            &multitrack_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut universal_settings.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut universal_settings.theme.light,
                            &multitrack_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut universal_settings.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut universal_settings.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut universal_settings.theme.waveforms, &value),
                    SettingId::UnlockInfo => persist_value(index, &mut universal_settings.unlock_info, &value),
                    _ => unimplemented!()
                }
            }
            _ => unimplemented!()
        }

        multitrack_mut.regenerate_manifest_in_memory()
    };

    match gui_context.update_multitrack(&mut mutation, &id.source_path()) {
        Ok(multitrack) => {
            let site = gui_context.site_ref();

            let multitrack_data = MultitrackData::from(&*multitrack, &site);
            let navigation_data = navigation_data(context, &site);

            editor_state.set_multitrack(multitrack_data);
            editor_state.set_navigation(navigation_data);

            if let Err(error) = multitrack.write_manifest_to_disk(context) {
                filesystem_error(error, "multitrack");
                return false;
            }
        }
        Err(err) => {
            match err {
                UpdateError::FilesystemError(error) => filesystem_error(error, "multitrack"),
                UpdateError::InvalidManifest => invalid_manifest_error("multitrack"),
                UpdateError::NotFound => not_found_error("multitrack", &id.source_path)
            }

            return false;
        }
    }

    true
}

pub fn persist_site(
    editor_state: EditorState,
    gui_context: &Arc<GuiContext>,
    id: Id,
    index: i32,
    value: SharedString
) -> bool {
    let context = &gui_context.context;

    let mut mutation = |site_mut: &mut Site| {
        match id.context_id {
            ContextId::ArtistDefaults => {
                let artist_defaults = &mut site_mut.manifest.settings.artist;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut artist_defaults.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut artist_defaults.discoverable, &value),
                    SettingId::Feeds => persist_value(index, &mut artist_defaults.feeds, &value),
                    SettingId::LocalPage => persist_value(index, &mut artist_defaults.local_page, &value),
                    SettingId::M3u => persist_value(index, &mut artist_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut artist_defaults.more_label, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut artist_defaults.platform_integration, &value),
                    SettingId::PodcastCategories => persist_value(index, &mut artist_defaults.podcast.categories, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut artist_defaults.podcast.explicit, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut artist_defaults.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut artist_defaults.theme.dark,
                            &SourcePath::root_path(),
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut artist_defaults.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut artist_defaults.theme.light,
                            &SourcePath::root_path(),
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut artist_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut artist_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut artist_defaults.theme.waveforms, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::CatalogDefaults => {
                let catalog_defaults = &mut site_mut.manifest.settings.catalog;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut catalog_defaults.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut catalog_defaults.discoverable, &value),
                    SettingId::Feeds => persist_value(index, &mut catalog_defaults.feeds, &value),
                    SettingId::LocalPage => persist_value(index, &mut catalog_defaults.local_page, &value),
                    SettingId::M3u => persist_value(index, &mut catalog_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut catalog_defaults.more_label, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut catalog_defaults.platform_integration, &value),
                    SettingId::PodcastCategories => persist_value(index, &mut catalog_defaults.podcast.categories, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut catalog_defaults.podcast.explicit, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut catalog_defaults.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut catalog_defaults.theme.dark,
                            &SourcePath::root_path(),
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut catalog_defaults.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut catalog_defaults.theme.light,
                            &SourcePath::root_path(),
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut catalog_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut catalog_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut catalog_defaults.theme.waveforms, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::MultitrackDefaults => {
                let multitrack_defaults = &mut site_mut.manifest.settings.multitrack;

                match id.setting_id {
                    SettingId::Artists => persist_value(index, &mut multitrack_defaults.artists, &value),
                    SettingId::CopyLink => persist_value(index, &mut multitrack_defaults.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut multitrack_defaults.discoverable, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut multitrack_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut multitrack_defaults.download_codes, &value),
                    SettingId::DownloadFormats => persist_value(index, &mut multitrack_defaults.download_formats, &value),
                    SettingId::DownloadLinks => persist_value(index, &mut multitrack_defaults.download_links, &value),
                    SettingId::Embedding => persist_value(index, &mut multitrack_defaults.embedding, &value),
                    SettingId::ExtraDownloads => persist_value(index, &mut multitrack_defaults.extra_downloads, &value),
                    SettingId::ExtrasLabel => persist_value(index, &mut multitrack_defaults.extras_label, &value),
                    SettingId::Feeds => persist_value(index, &mut multitrack_defaults.feeds, &value),
                    SettingId::LocalPage => persist_value(index, &mut multitrack_defaults.local_page, &value),
                    SettingId::M3u => persist_value(index, &mut multitrack_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut multitrack_defaults.more_label, &value),
                    SettingId::Order => persist_value(index, &mut multitrack_defaults.order, &value),
                    SettingId::PaymentInfo => persist_value(index, &mut multitrack_defaults.payment_info, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut multitrack_defaults.platform_integration, &value),
                    SettingId::PodcastCategories => persist_value(index, &mut multitrack_defaults.podcast.categories, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut multitrack_defaults.podcast.explicit, &value),
                    SettingId::Presentation => persist_value(index, &mut multitrack_defaults.presentation, &value),
                    SettingId::Price => persist_value(index, &mut multitrack_defaults.price, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut multitrack_defaults.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut multitrack_defaults.theme.dark,
                            &SourcePath::root_path(),
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut multitrack_defaults.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut multitrack_defaults.theme.light,
                            &SourcePath::root_path(),
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut multitrack_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut multitrack_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut multitrack_defaults.theme.waveforms, &value),
                    SettingId::UnlockInfo => persist_value(index, &mut multitrack_defaults.unlock_info, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::SiteSettings => {
                let site_settings = &mut site_mut.manifest.settings.site;

                match id.setting_id {
                    SettingId::ArtistAttribution => persist_value(index, &mut site_settings.artist_attribution, &value),
                    SettingId::Assets => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut site_settings.assets,
                            &SourcePath::root_path(),
                            &value
                        )
                    }
                    SettingId::BaseUrl => persist_value(index, &mut site_settings.base_url, &value),
                    // SettingId::CacheOptimization => persist_value(index, &mut site_settings.cache_optimization, &value),
                    SettingId::CleanUrls => persist_value(index, &mut site_settings.clean_urls, &value),
                    SettingId::DisableFaircampSignature => persist_value(index, &mut site_settings.disable_faircamp_signature, &value),
                    SettingId::DisableFavicon => persist_value(index, &mut site_settings.disable_favicon, &value),
                    SettingId::Language => persist_value(index, &mut site_settings.language, &value),
                    SettingId::Links => persist_value(index, &mut site_settings.links, &value),
                    SettingId::Metadata => persist_value(index, &mut site_settings.metadata, &value),
                    SettingId::Title => persist_value(index, &mut site_settings.title, &value),
                    SettingId::UrlSeed => persist_value(index, &mut site_settings.url_seed, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::TrackDefaults => {
                let track_defaults = &mut site_mut.manifest.settings.track;

                match id.setting_id {
                    SettingId::Artists => persist_value(index, &mut track_defaults.artists, &value),
                    SettingId::CopyLink => persist_value(index, &mut track_defaults.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut track_defaults.discoverable, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut track_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut track_defaults.download_codes, &value),
                    SettingId::DownloadFormats => persist_value(index, &mut track_defaults.download_formats, &value),
                    SettingId::DownloadLinks => persist_value(index, &mut track_defaults.download_links, &value),
                    SettingId::Embedding => persist_value(index, &mut track_defaults.embedding, &value),
                    SettingId::ExtraDownloads => persist_value(index, &mut track_defaults.extra_downloads, &value),
                    SettingId::ExtrasLabel => persist_value(index, &mut track_defaults.extras_label, &value),
                    SettingId::LocalPage => persist_value(index, &mut track_defaults.local_page, &value),
                    SettingId::MoreLabel => persist_value(index, &mut track_defaults.more_label, &value),
                    SettingId::Numbering => persist_value(index, &mut track_defaults.numbering, &value),
                    SettingId::PaymentInfo => persist_value(index, &mut track_defaults.payment_info, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut track_defaults.platform_integration, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut track_defaults.podcast_explicit, &value),
                    SettingId::Price => persist_value(index, &mut track_defaults.price, &value),
                    SettingId::Streamable => persist_value(index, &mut track_defaults.streamable, &value),
                    SettingId::SpeedControls => persist_value(index, &mut track_defaults.speed_controls, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut track_defaults.streaming_quality, &value),
                    SettingId::TagsAlbum => persist_value(index, &mut track_defaults.tags.album, &value),
                    SettingId::TagsAlbumArtist => persist_value(index, &mut track_defaults.tags.album_artist, &value),
                    SettingId::TagsArtist => persist_value(index, &mut track_defaults.tags.artist, &value),
                    SettingId::TagsImage => persist_value(index, &mut track_defaults.tags.image, &value),
                    SettingId::TagsMode => persist_value(index, &mut track_defaults.tags.mode, &value),
                    SettingId::TagsTitle => persist_value(index, &mut track_defaults.tags.title, &value),
                    SettingId::TagsTrack => persist_value(index, &mut track_defaults.tags.track, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut track_defaults.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut track_defaults.theme.dark,
                            &SourcePath::root_path(),
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut track_defaults.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut track_defaults.theme.light,
                            &SourcePath::root_path(),
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut track_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut track_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut track_defaults.theme.waveforms, &value),
                    SettingId::UnlockInfo => persist_value(index, &mut track_defaults.unlock_info, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::UniversalSettings => {
                let universal_defaults = &mut site_mut.manifest.settings.universal;

                match id.setting_id {
                    SettingId::Artists => persist_value(index, &mut universal_defaults.artists, &value),
                    SettingId::CopyLink => persist_value(index, &mut universal_defaults.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut universal_defaults.discoverable, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut universal_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut universal_defaults.download_codes, &value),
                    SettingId::DownloadFormats => persist_value(index, &mut universal_defaults.download_formats, &value),
                    SettingId::DownloadLinks => persist_value(index, &mut universal_defaults.download_links, &value),
                    SettingId::Embedding => persist_value(index, &mut universal_defaults.embedding, &value),
                    SettingId::ExtraDownloads => persist_value(index, &mut universal_defaults.extra_downloads, &value),
                    SettingId::ExtrasLabel => persist_value(index, &mut universal_defaults.extras_label, &value),
                    SettingId::Feeds => persist_value(index, &mut universal_defaults.feeds, &value),
                    SettingId::LocalPage => persist_value(index, &mut universal_defaults.local_page, &value),
                    SettingId::M3u => persist_value(index, &mut universal_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut universal_defaults.more_label, &value),
                    SettingId::PaymentInfo => persist_value(index, &mut universal_defaults.payment_info, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut universal_defaults.platform_integration, &value),
                    SettingId::PodcastCategories => persist_value(index, &mut universal_defaults.podcast.categories, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut universal_defaults.podcast.explicit, &value),
                    SettingId::Price => persist_value(index, &mut universal_defaults.price, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut universal_defaults.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut universal_defaults.theme.dark,
                            &SourcePath::root_path(),
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut universal_defaults.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut universal_defaults.theme.light,
                            &SourcePath::root_path(),
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut universal_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut universal_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut universal_defaults.theme.waveforms, &value),
                    SettingId::UnlockInfo => persist_value(index, &mut universal_defaults.unlock_info, &value),
                    _ => unimplemented!()
                }
            }
            _ => unimplemented!()
        }

        site_mut.regenerate_manifest_in_memory()
    };

    match gui_context.update_site(&mut mutation) {
        Ok(site) => {
            let navigation_data = navigation_data(context, &site);
            let site_data = SiteData::from(&gui_context.context, &*site);

            editor_state.set_site(site_data);
            editor_state.set_navigation(navigation_data);

            if let Err(error) = site.write_manifest_to_disk(context) {
                filesystem_error(error, "site");
                return false;
            }
        }
        Err(err) => {
            match err {
                UpdateError::FilesystemError(error) => filesystem_error(error, "site"),
                UpdateError::InvalidManifest => invalid_manifest_error("site"),
                UpdateError::NotFound => {
                    // The site has a fixed source path, therefore we can
                    // assume it can never not be found (due to having
                    // moved – which it can't).
                    unreachable!()
                }
            }

            return false;
        }
    }

    true
}

pub fn persist_site_group(
    editor_state: EditorState,
    gui_context: &Arc<GuiContext>,
    id: Id,
    index: i32,
    value: SharedString
) -> bool {
    let context = &gui_context.context;

    let mut mutation = |site_group_mut: &mut SiteGroup| {
        match id.context_id {
            ContextId::ArtistDefaults => {
                let artist_defaults = &mut site_group_mut.manifest.settings.artist;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut artist_defaults.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut artist_defaults.discoverable, &value),
                    SettingId::Feeds => persist_value(index, &mut artist_defaults.feeds, &value),
                    SettingId::LocalPage => persist_value(index, &mut artist_defaults.local_page, &value),
                    SettingId::M3u => persist_value(index, &mut artist_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut artist_defaults.more_label, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut artist_defaults.platform_integration, &value),
                    SettingId::PodcastCategories => persist_value(index, &mut artist_defaults.podcast.categories, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut artist_defaults.podcast.explicit, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut artist_defaults.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut artist_defaults.theme.dark,
                            &site_group_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut artist_defaults.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut artist_defaults.theme.light,
                            &site_group_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut artist_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut artist_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut artist_defaults.theme.waveforms, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::CatalogDefaults => {
                let catalog_defaults = &mut site_group_mut.manifest.settings.catalog;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut catalog_defaults.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut catalog_defaults.discoverable, &value),
                    SettingId::Feeds => persist_value(index, &mut catalog_defaults.feeds, &value),
                    SettingId::LocalPage => persist_value(index, &mut catalog_defaults.local_page, &value),
                    SettingId::M3u => persist_value(index, &mut catalog_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut catalog_defaults.more_label, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut catalog_defaults.platform_integration, &value),
                    SettingId::PodcastCategories => persist_value(index, &mut catalog_defaults.podcast.categories, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut catalog_defaults.podcast.explicit, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut catalog_defaults.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut catalog_defaults.theme.dark,
                            &site_group_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut catalog_defaults.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut catalog_defaults.theme.light,
                            &site_group_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut catalog_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut catalog_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut catalog_defaults.theme.waveforms, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::MultitrackDefaults => {
                let multitrack_defaults = &mut site_group_mut.manifest.settings.multitrack;

                match id.setting_id {
                    SettingId::Artists => persist_value(index, &mut multitrack_defaults.artists, &value),
                    SettingId::CopyLink => persist_value(index, &mut multitrack_defaults.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut multitrack_defaults.discoverable, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut multitrack_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut multitrack_defaults.download_codes, &value),
                    SettingId::DownloadFormats => persist_value(index, &mut multitrack_defaults.download_formats, &value),
                    SettingId::DownloadLinks => persist_value(index, &mut multitrack_defaults.download_links, &value),
                    SettingId::ExtraDownloads => persist_value(index, &mut multitrack_defaults.extra_downloads, &value),
                    SettingId::ExtrasLabel => persist_value(index, &mut multitrack_defaults.extras_label, &value),
                    SettingId::Feeds => persist_value(index, &mut multitrack_defaults.feeds, &value),
                    SettingId::LocalPage => persist_value(index, &mut multitrack_defaults.local_page, &value),
                    SettingId::M3u => persist_value(index, &mut multitrack_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut multitrack_defaults.more_label, &value),
                    SettingId::Order => persist_value(index, &mut multitrack_defaults.order, &value),
                    SettingId::PaymentInfo => persist_value(index, &mut multitrack_defaults.payment_info, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut multitrack_defaults.platform_integration, &value),
                    SettingId::PodcastCategories => persist_value(index, &mut multitrack_defaults.podcast.categories, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut multitrack_defaults.podcast.explicit, &value),
                    SettingId::Presentation => persist_value(index, &mut multitrack_defaults.presentation, &value),
                    SettingId::Price => persist_value(index, &mut multitrack_defaults.price, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut multitrack_defaults.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut multitrack_defaults.theme.dark,
                            &site_group_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut multitrack_defaults.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut multitrack_defaults.theme.light,
                            &site_group_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut multitrack_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut multitrack_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut multitrack_defaults.theme.waveforms, &value),
                    SettingId::UnlockInfo => persist_value(index, &mut multitrack_defaults.unlock_info, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::TrackDefaults => {
                let track_defaults = &mut site_group_mut.manifest.settings.track;

                match id.setting_id {
                    SettingId::Artists => persist_value(index, &mut track_defaults.artists, &value),
                    SettingId::CopyLink => persist_value(index, &mut track_defaults.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut track_defaults.discoverable, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut track_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut track_defaults.download_codes, &value),
                    SettingId::DownloadFormats => persist_value(index, &mut track_defaults.download_formats, &value),
                    SettingId::DownloadLinks => persist_value(index, &mut track_defaults.download_links, &value),
                    SettingId::Embedding => persist_value(index, &mut track_defaults.embedding, &value),
                    SettingId::ExtraDownloads => persist_value(index, &mut track_defaults.extra_downloads, &value),
                    SettingId::ExtrasLabel => persist_value(index, &mut track_defaults.extras_label, &value),
                    SettingId::LocalPage => persist_value(index, &mut track_defaults.local_page, &value),
                    SettingId::MoreLabel => persist_value(index, &mut track_defaults.more_label, &value),
                    SettingId::Numbering => persist_value(index, &mut track_defaults.numbering, &value),
                    SettingId::PaymentInfo => persist_value(index, &mut track_defaults.payment_info, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut track_defaults.platform_integration, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut track_defaults.podcast_explicit, &value),
                    SettingId::Price => persist_value(index, &mut track_defaults.price, &value),
                    SettingId::Streamable => persist_value(index, &mut track_defaults.streamable, &value),
                    SettingId::SpeedControls => persist_value(index, &mut track_defaults.speed_controls, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut track_defaults.streaming_quality, &value),
                    SettingId::TagsAlbum => persist_value(index, &mut track_defaults.tags.album, &value),
                    SettingId::TagsAlbumArtist => persist_value(index, &mut track_defaults.tags.album_artist, &value),
                    SettingId::TagsArtist => persist_value(index, &mut track_defaults.tags.artist, &value),
                    SettingId::TagsImage => persist_value(index, &mut track_defaults.tags.image, &value),
                    SettingId::TagsMode => persist_value(index, &mut track_defaults.tags.mode, &value),
                    SettingId::TagsTitle => persist_value(index, &mut track_defaults.tags.title, &value),
                    SettingId::TagsTrack => persist_value(index, &mut track_defaults.tags.track, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut track_defaults.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut track_defaults.theme.dark,
                            &site_group_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut track_defaults.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut track_defaults.theme.light,
                            &site_group_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut track_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut track_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut track_defaults.theme.waveforms, &value),
                    SettingId::UnlockInfo => persist_value(index, &mut track_defaults.unlock_info, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::UniversalSettings => {
                let universal_defaults = &mut site_group_mut.manifest.settings.universal;

                match id.setting_id {
                    SettingId::Artists => persist_value(index, &mut universal_defaults.artists, &value),
                    SettingId::CopyLink => persist_value(index, &mut universal_defaults.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut universal_defaults.discoverable, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut universal_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut universal_defaults.download_codes, &value),
                    SettingId::DownloadFormats => persist_value(index, &mut universal_defaults.download_formats, &value),
                    SettingId::DownloadLinks => persist_value(index, &mut universal_defaults.download_links, &value),
                    SettingId::Embedding => persist_value(index, &mut universal_defaults.embedding, &value),
                    SettingId::ExtraDownloads => persist_value(index, &mut universal_defaults.extra_downloads, &value),
                    SettingId::ExtrasLabel => persist_value(index, &mut universal_defaults.extras_label, &value),
                    SettingId::Feeds => persist_value(index, &mut universal_defaults.feeds, &value),
                    SettingId::LocalPage => persist_value(index, &mut universal_defaults.local_page, &value),
                    SettingId::M3u => persist_value(index, &mut universal_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut universal_defaults.more_label, &value),
                    SettingId::PaymentInfo => persist_value(index, &mut universal_defaults.payment_info, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut universal_defaults.platform_integration, &value),
                    SettingId::PodcastCategories => persist_value(index, &mut universal_defaults.podcast.categories, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut universal_defaults.podcast.explicit, &value),
                    SettingId::Price => persist_value(index, &mut universal_defaults.price, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut universal_defaults.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut universal_defaults.theme.dark,
                            &site_group_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut universal_defaults.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut universal_defaults.theme.light,
                            &site_group_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut universal_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut universal_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut universal_defaults.theme.waveforms, &value),
                    SettingId::UnlockInfo => persist_value(index, &mut universal_defaults.unlock_info, &value),
                    _ => unimplemented!()
                }
            }
            _ => unimplemented!()
        }

        site_group_mut.regenerate_manifest_in_memory()
    };

    match gui_context.update_site_group(&mut mutation, &id.source_path()) {
        Ok(site_group) => {
            let site = gui_context.site_ref();

            let navigation_data = navigation_data(context, &site);
            let site_group_data = SiteGroupData::from(&*site_group);

            editor_state.set_site_group(site_group_data);
            editor_state.set_navigation(navigation_data);

            if let Err(error) = site_group.write_manifest_to_disk(context) {
                filesystem_error(error, "defaults");
                return false;
            }
        }
        Err(err) => {
            match err {
                UpdateError::FilesystemError(error) => filesystem_error(error, "defaults"),
                UpdateError::InvalidManifest => invalid_manifest_error("defaults"),
                UpdateError::NotFound => not_found_error("defaults", &id.source_path)
            }

            return false;
        }
    }

    true
}

pub fn persist_track(
    editor_state: EditorState,
    gui_context: &Arc<GuiContext>,
    id: Id,
    index: i32,
    value: SharedString
) -> bool {
    let context = &gui_context.context;

    let mut mutation = |track_mut: &mut Track| {
        match id.context_id {
            ContextId::TrackSettings => {
                let track_settings = &mut track_mut.manifest.settings;

                match id.setting_id {
                    SettingId::Artists => persist_value(index, &mut track_settings.artists, &value),
                    SettingId::CopyLink => persist_value(index, &mut track_settings.copy_link, &value),
                    SettingId::Cover => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut track_settings.cover,
                            &track_mut.source_path,
                            &value
                        )
                    }
                    SettingId::CoverDescription => persist_value(index, &mut track_settings.cover_description, &value),
                    SettingId::Discoverable => persist_value(index, &mut track_settings.discoverable, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut track_settings.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut track_settings.download_codes, &value),
                    SettingId::DownloadFormats => persist_value(index, &mut track_settings.download_formats, &value),
                    SettingId::DownloadLinks => persist_value(index, &mut track_settings.download_links, &value),
                    SettingId::Embedding => persist_value(index, &mut track_settings.embedding, &value),
                    SettingId::ExternalPage => persist_value(index, &mut track_settings.external_page, &value),
                    SettingId::ExtraDownloads => persist_value(index, &mut track_settings.extra_downloads, &value),
                    SettingId::ExtrasLabel => persist_value(index, &mut track_settings.extras_label, &value),
                    SettingId::Homepage => persist_value(index, &mut track_settings.homepage, &value),
                    SettingId::Links => persist_value(index, &mut track_settings.links, &value),
                    SettingId::LocalPage => persist_value(index, &mut track_settings.local_page, &value),
                    SettingId::More => persist_value(index, &mut track_settings.more, &value),
                    SettingId::MoreLabel => persist_value(index, &mut track_settings.more_label, &value),
                    SettingId::Number => persist_value(index, &mut track_settings.number, &value),
                    SettingId::Numbering => persist_value(index, &mut track_settings.numbering, &value),
                    SettingId::Offline => persist_value(index, &mut track_settings.offline, &value),
                    SettingId::PaymentInfo => persist_value(index, &mut track_settings.payment_info, &value),
                    SettingId::Permalink => persist_value(index, &mut track_settings.permalink, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut track_settings.platform_integration, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut track_settings.podcast_explicit, &value),
                    SettingId::Price => persist_value(index, &mut track_settings.price, &value),
                    SettingId::Published => persist_value(index, &mut track_settings.published, &value),
                    SettingId::Released => persist_value(index, &mut track_settings.released, &value),
                    SettingId::Streamable => persist_value(index, &mut track_settings.streamable, &value),
                    SettingId::SpeedControls => persist_value(index, &mut track_settings.speed_controls, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut track_settings.streaming_quality, &value),
                    SettingId::Synopsis => persist_value(index, &mut track_settings.synopsis, &value),
                    SettingId::TagsAlbum => persist_value(index, &mut track_settings.tags.album, &value),
                    SettingId::TagsAlbumArtist => persist_value(index, &mut track_settings.tags.album_artist, &value),
                    SettingId::TagsArtist => persist_value(index, &mut track_settings.tags.artist, &value),
                    SettingId::TagsImage => persist_value(index, &mut track_settings.tags.image, &value),
                    SettingId::TagsMode => persist_value(index, &mut track_settings.tags.mode, &value),
                    SettingId::TagsTitle => persist_value(index, &mut track_settings.tags.title, &value),
                    SettingId::TagsTrack => persist_value(index, &mut track_settings.tags.track, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut track_settings.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut track_settings.theme.dark,
                            &track_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut track_settings.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut track_settings.theme.light,
                            &track_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut track_settings.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut track_settings.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut track_settings.theme.waveforms, &value),
                    SettingId::Title => persist_value(index, &mut track_settings.title, &value),
                    SettingId::Unlisted => persist_value(index, &mut track_settings.unlisted, &value),
                    SettingId::UnlockInfo => persist_value(index, &mut track_settings.unlock_info, &value),
                    SettingId::Updated => persist_value(index, &mut track_settings.updated, &value),
                    _ => unimplemented!()
                }
            }
            _ => unimplemented!()
        }

        track_mut.regenerate_manifest_in_memory()
    };

    match gui_context.update_track(&mut mutation, &id.source_path()) {
        Ok(track) => {
            let site = gui_context.site_ref();

            let navigation_data = navigation_data(context, &site);
            let track_data = TrackData::from(&*track);

            editor_state.set_track(track_data);
            editor_state.set_navigation(navigation_data);

            if let Err(error) = track.write_manifest_to_disk(context) {
                filesystem_error(error, "track");
                return false;
            }
        }
        Err(err) => {
            match err {
                UpdateError::FilesystemError(error) => filesystem_error(error, "track"),
                UpdateError::InvalidManifest => invalid_manifest_error("track"),
                UpdateError::NotFound => not_found_error("track", &id.source_path)
            }

            return false;
        }
    }

    true
}

pub fn persist_track_group(
    editor_state: EditorState,
    gui_context: &Arc<GuiContext>,
    id: Id,
    index: i32,
    value: SharedString
) -> bool {
    let context = &gui_context.context;

    let mut mutation = |track_group_mut: &mut TrackGroup| {
        match id.context_id {
            ContextId::TrackDefaults => {
                let track_defaults = &mut track_group_mut.manifest.settings;

                match id.setting_id {
                    SettingId::Artists => persist_value(index, &mut track_defaults.artists, &value),
                    SettingId::CopyLink => persist_value(index, &mut track_defaults.copy_link, &value),
                    SettingId::Discoverable => persist_value(index, &mut track_defaults.discoverable, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut track_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut track_defaults.download_codes, &value),
                    SettingId::DownloadFormats => persist_value(index, &mut track_defaults.download_formats, &value),
                    SettingId::DownloadLinks => persist_value(index, &mut track_defaults.download_links, &value),
                    SettingId::Embedding => persist_value(index, &mut track_defaults.embedding, &value),
                    SettingId::ExtraDownloads => persist_value(index, &mut track_defaults.extra_downloads, &value),
                    SettingId::ExtrasLabel => persist_value(index, &mut track_defaults.extras_label, &value),
                    SettingId::LocalPage => persist_value(index, &mut track_defaults.local_page, &value),
                    SettingId::MoreLabel => persist_value(index, &mut track_defaults.more_label, &value),
                    SettingId::Numbering => persist_value(index, &mut track_defaults.numbering, &value),
                    SettingId::PaymentInfo => persist_value(index, &mut track_defaults.payment_info, &value),
                    SettingId::PlatformIntegration => persist_value(index, &mut track_defaults.platform_integration, &value),
                    SettingId::PodcastExplicit => persist_value(index, &mut track_defaults.podcast_explicit, &value),
                    SettingId::Price => persist_value(index, &mut track_defaults.price, &value),
                    SettingId::SpeedControls => persist_value(index, &mut track_defaults.speed_controls, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut track_defaults.streaming_quality, &value),
                    SettingId::TagsAlbum => persist_value(index, &mut track_defaults.tags.album, &value),
                    SettingId::TagsAlbumArtist => persist_value(index, &mut track_defaults.tags.album_artist, &value),
                    SettingId::TagsArtist => persist_value(index, &mut track_defaults.tags.artist, &value),
                    SettingId::TagsImage => persist_value(index, &mut track_defaults.tags.image, &value),
                    SettingId::TagsMode => persist_value(index, &mut track_defaults.tags.mode, &value),
                    SettingId::TagsTitle => persist_value(index, &mut track_defaults.tags.title, &value),
                    SettingId::TagsTrack => persist_value(index, &mut track_defaults.tags.track, &value),
                    SettingId::ThemeCoverGenerator => persist_value(index, &mut track_defaults.theme.cover_generator, &value),
                    SettingId::ThemeDark => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut track_defaults.theme.dark,
                            &track_group_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeFont => persist_value(index, &mut track_defaults.theme.font, &value),
                    SettingId::ThemeLight => {
                        persist_value_extended(
                            &gui_context.cache,
                            &gui_context.context,
                            index,
                            &mut track_defaults.theme.light,
                            &track_group_mut.source_path,
                            &value
                        )
                    }
                    SettingId::ThemeMode => persist_value(index, &mut track_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut track_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut track_defaults.theme.waveforms, &value),
                    SettingId::UnlockInfo => persist_value(index, &mut track_defaults.unlock_info, &value),
                    _ => unimplemented!()
                }
            }
            _ => unimplemented!()
        }

        track_group_mut.regenerate_manifest_in_memory()
    };

    match gui_context.update_track_group(&mut mutation, &id.source_path()) {
        Ok(track_group) => {
            let site = gui_context.site_ref();

            let navigation_data = navigation_data(context, &site);
            let track_group_data = TrackGroupData::from(&*track_group);

            editor_state.set_track_group(track_group_data);
            editor_state.set_navigation(navigation_data);

            if let Err(error) = track_group.write_manifest_to_disk(context) {
                filesystem_error(error, "defaults");
                return false;
            }
        }
        Err(err) => {
            match err {
                UpdateError::FilesystemError(error) => filesystem_error(error, "defaults"),
                UpdateError::InvalidManifest => invalid_manifest_error("defaults"),
                UpdateError::NotFound => not_found_error("defaults", &id.source_path)
            }

            return false;
        }
    }

    true
}

fn persist_value<S: Scoping, T: FromEditor>(
    index: i32,
    setting: &mut Setting<S, T>,
    value: &SharedString
) {
    if let Some(typed_value) = T::from_editor(value.as_str()) {
        setting.set(index, typed_value);
    } else {
        setting.unset(index);
    }
}


fn persist_value_extended<S: Scoping, T: FromEditorExtended>(
    cache: &Mutex<Cache>,
    context: &Context,
    index: i32,
    setting: &mut Setting<S, T>,
    source_path: &SourcePath,
    value: &SharedString
) {
    if let Some(typed_value) = T::from_editor_extended(
        cache,
        context,
        source_path,
        value.as_str()
    ) {
        setting.set(index, typed_value);
    } else {
        setting.unset(index);
    }
}
