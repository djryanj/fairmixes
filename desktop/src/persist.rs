// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use slint::{
    ComponentHandle,
    SharedString
};

use faircamp_core::{
    Artist,
    Catalog,
    Multitrack,
    Reporter,
    Scoping,
    Setting,
    Site,
    SiteGroup,
    SourcePath,
    Track,
    TrackGroup
};

use crate::{
    ArtistData,
    CatalogData,
    ContextId,
    FromEditor,
    Globals,
    GuiContext,
    Id,
    MultitrackData,
    ObjectId,
    SettingId,
    SiteData,
    SiteGroupData,
    SiteWindow,
    TrackData,
    TrackGroupData
};

// TODO: At some point find out why we need the 'static lifetime here
// (maybe it's important after all, this is only what the compiler suggested
// and worked ...) Maybe we can even prevent having to specify this over and
// over by specifying the bound in one spot (with the trait definiton?), and
// maybe specifying it tied to some dynamic lifetime rather than static.
pub fn bind_persist_manifest<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    site_window: &SiteWindow
) {
    let gui_context = Arc::clone(&gui_context);

    let site_window_weak = site_window.as_weak();

    site_window.global::<Globals>().on_persist_manifest(move |
        content,
        object_type,
        source_path
    | {
        let site_window = site_window_weak.unwrap();
        let source_path = SourcePath::new(source_path.to_string());

        match object_type {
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
                        let artist_data = ArtistData::from(&*artist);
                        site_window.set_artist(artist_data);

                        artist.write_manifest_to_disk(&gui_context.context);
                    }
                    Err(err) => {
                        // TODO: Handle (popup?)
                        todo!()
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
                        let catalog_data = CatalogData::from(&*catalog);
                        site_window.set_catalog(catalog_data);

                        catalog.write_manifest_to_disk(&gui_context.context);
                    }
                    Err(err) => {
                        // TODO: Handle (popup?)
                        todo!()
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
                        let multitrack_data = MultitrackData::from(&*multitrack);
                        site_window.set_multitrack(multitrack_data);

                        multitrack.write_manifest_to_disk(&gui_context.context);
                    }
                    Err(err) => {
                        // TODO: Handle (popup?)
                        todo!()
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
                        let track_group_data = TrackGroupData::from(&*track_group);
                        site_window.set_track_group(track_group_data);

                        track_group.write_manifest_to_disk(&gui_context.context);
                    }
                    Err(err) => {
                        // TODO: Handle (popup?)
                        todo!()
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
                        let site_data = SiteData::from(&gui_context.context, &*site);
                        site_window.set_site(site_data);

                        site.write_manifest_to_disk(&gui_context.context);
                    }
                    Err(err) => {
                        // TODO: Handle (popup?)
                        todo!()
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
                        let site_group_data = SiteGroupData::from(&*site_group);
                        site_window.set_site_group(site_group_data);

                        site_group.write_manifest_to_disk(&gui_context.context);
                    }
                    Err(err) => {
                        // TODO: Handle (popup?)
                        todo!()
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
                        let track_data = TrackData::from(&*track);
                        site_window.set_track(track_data);

                        track.write_manifest_to_disk(&gui_context.context);
                    }
                    Err(err) => {
                        // TODO: Handle (popup?)
                        todo!()
                    }
                }
            }
        }

        site_window.invoke_notify_saved();
    });
}

pub fn bind_persist_set<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    site_window: &SiteWindow
) {
    let gui_context = Arc::clone(gui_context);
    let site_window_weak = site_window.as_weak();

    site_window.global::<Globals>().on_persist_set(move |id, index, value| {
        let site_window = site_window_weak.unwrap();

        dbg!(&id, index, &value);

        match id.object_id {
            ObjectId::Artist => {
                persist_artist(
                    &gui_context,
                    id,
                    index,
                    site_window,
                    value
                )
            }
            ObjectId::Catalog => {
                persist_catalog(
                    &gui_context,
                    id,
                    index,
                    site_window,
                    value
                )
            }
            ObjectId::Multitrack => {
                persist_multitrack(
                    &gui_context,
                    id,
                    index,
                    site_window,
                    value
                )
            }
            ObjectId::Site => {
                persist_site(
                    &gui_context,
                    id,
                    index,
                    site_window,
                    value
                )
            }
            ObjectId::SiteGroup => {
                persist_site_group(
                    &gui_context,
                    id,
                    index,
                    site_window,
                    value
                )
            },
            ObjectId::Track => {
                persist_track(
                    &gui_context,
                    id,
                    index,
                    site_window,
                    value
                )
            }
            ObjectId::TrackGroup => {
                persist_track_group(
                    &gui_context,
                    id,
                    index,
                    site_window,
                    value
                )
            }
        }
    });
}

pub fn persist_artist<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    id: Id,
    index: i32,
    site_window: SiteWindow,
    value: SharedString
) {
    let context = &gui_context.context;

    let mut mutation = |artist_mut: &mut Artist| {
        match id.context_id {
            ContextId::Locals => {
                let locals = &mut artist_mut.manifest.locals;

                match id.setting_id {
                    SettingId::Aliases => persist_value(index, &mut locals.aliases, &value),
                    SettingId::CopyLink => persist_value(index, &mut locals.copy_link, &value),
                    SettingId::FalseAliases => persist_value(index, &mut locals.false_aliases, &value),
                    SettingId::IndexPage => persist_value(index, &mut locals.index_page, &value),
                    SettingId::M3u => persist_value(index, &mut locals.m3u, &value),
                    SettingId::More => persist_value(index, &mut locals.more, &value),
                    SettingId::MoreLabel => persist_value(index, &mut locals.more_label, &value),
                    SettingId::Offline => persist_value(index, &mut locals.offline, &value),
                    SettingId::Permalink => persist_value(index, &mut locals.permalink, &value),
                    SettingId::Name => persist_value(index, &mut locals.name, &value),
                    SettingId::Synopsis => persist_value(index, &mut locals.synopsis, &value),
                    SettingId::ThemeMode => persist_value(index, &mut locals.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut locals.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut locals.theme.waveforms, &value),
                    SettingId::Unlisted => persist_value(index, &mut locals.unlisted, &value),
                    _ => unimplemented!()
                }
            }
            _ => unimplemented!()
        }

        artist_mut.regenerate_manifest_in_memory(context)
    };

    match gui_context.update_artist(&mut mutation, &id.source_path()) {
        Ok(artist) => {
            let artist_data = ArtistData::from(&*artist);
            site_window.set_artist(artist_data);

            artist.write_manifest_to_disk(context);
        }
        Err(err) => {
            // TODO: Handle (popup?)
            todo!()
        }
    }
}

pub fn persist_catalog<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    id: Id,
    index: i32,
    site_window: SiteWindow,
    value: SharedString
) {
    let context = &gui_context.context;

    let mut mutation = |catalog_mut: &mut Catalog| {
        match id.context_id {
            ContextId::Locals => {
                let locals = &mut catalog_mut.manifest.locals;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut locals.copy_link, &value),
                    SettingId::IndexPage => persist_value(index, &mut locals.index_page, &value),
                    SettingId::M3u => persist_value(index, &mut locals.m3u, &value),
                    SettingId::More => persist_value(index, &mut locals.more, &value),
                    SettingId::MoreLabel => persist_value(index, &mut locals.more_label, &value),
                    SettingId::Offline => persist_value(index, &mut locals.offline, &value),
                    SettingId::Permalink => persist_value(index, &mut locals.permalink, &value),
                    SettingId::Synopsis => persist_value(index, &mut locals.synopsis, &value),
                    SettingId::Title => persist_value(index, &mut locals.title, &value),
                    SettingId::ThemeMode => persist_value(index, &mut locals.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut locals.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut locals.theme.waveforms, &value),
                    SettingId::Unlisted => persist_value(index, &mut locals.unlisted, &value),
                    _ => unimplemented!()
                }
            }
            _ => unimplemented!()
        }

        catalog_mut.regenerate_manifest_in_memory(context)
    };

    match gui_context.update_catalog(&mut mutation, &id.source_path()) {
        Ok(catalog) => {
            let catalog_data = CatalogData::from(&*catalog);
            site_window.set_catalog(catalog_data);

            catalog.write_manifest_to_disk(context);
        }
        Err(err) => {
            // TODO: Handle (popup?)
            todo!()
        }
    }
}

pub fn persist_multitrack<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    id: Id,
    index: i32,
    site_window: SiteWindow,
    value: SharedString
) {
    let context = &gui_context.context;

    let mut mutation = |multitrack_mut: &mut Multitrack| {
        match id.context_id {
            ContextId::Locals => {
                let locals = &mut multitrack_mut.manifest.locals;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut locals.copy_link, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut locals.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut locals.download_codes, &value),
                    SettingId::IndexPage => persist_value(index, &mut locals.index_page, &value),
                    SettingId::M3u => persist_value(index, &mut locals.m3u, &value),
                    SettingId::More => persist_value(index, &mut locals.more, &value),
                    SettingId::MoreLabel => persist_value(index, &mut locals.more_label, &value),
                    SettingId::Offline => persist_value(index, &mut locals.offline, &value),
                    SettingId::Permalink => persist_value(index, &mut locals.permalink, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut locals.streaming_quality, &value),
                    SettingId::Synopsis => persist_value(index, &mut locals.synopsis, &value),
                    SettingId::ThemeMode => persist_value(index, &mut locals.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut locals.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut locals.theme.waveforms, &value),
                    SettingId::Title => persist_value(index, &mut locals.title, &value),
                    SettingId::TrackNumbering => persist_value(index, &mut locals.track_numbering, &value),
                    SettingId::Unlisted => persist_value(index, &mut locals.unlisted, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::TrackDefaults => {
                let track_defaults = &mut multitrack_mut.manifest.defaults;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut track_defaults.copy_link, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut track_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut track_defaults.download_codes, &value),
                    SettingId::MoreLabel => persist_value(index, &mut track_defaults.more_label, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut track_defaults.streaming_quality, &value),
                    SettingId::ThemeMode => persist_value(index, &mut track_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut track_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut track_defaults.theme.waveforms, &value),
                    SettingId::TrackNumbering => persist_value(index, &mut track_defaults.track_numbering, &value),
                    _ => unimplemented!()
                }
            }
            _ => unimplemented!()
        }

        multitrack_mut.regenerate_manifest_in_memory(context)
    };

    match gui_context.update_multitrack(&mut mutation, &id.source_path()) {
        Ok(multitrack) => {
            let multitrack_data = MultitrackData::from(&*multitrack);
            site_window.set_multitrack(multitrack_data);

            multitrack.write_manifest_to_disk(context);
        }
        Err(err) => {
            // TODO: Handle (popup?)
            todo!()
        }
    }
}

pub fn persist_site<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    id: Id,
    index: i32,
    site_window: SiteWindow,
    value: SharedString
) {
    let context = &gui_context.context;

    let mut mutation = |site_mut: &mut Site| {
        match id.context_id {
            ContextId::ArtistDefaults => {
                let artist_defaults = &mut site_mut.manifest.defaults.artist;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut artist_defaults.copy_link, &value),
                    SettingId::M3u => persist_value(index, &mut artist_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut artist_defaults.more_label, &value),
                    SettingId::ThemeMode => persist_value(index, &mut artist_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut artist_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut artist_defaults.theme.waveforms, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::CatalogDefaults => {
                let catalog_defaults = &mut site_mut.manifest.defaults.catalog;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut catalog_defaults.copy_link, &value),
                    SettingId::M3u => persist_value(index, &mut catalog_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut catalog_defaults.more_label, &value),
                    SettingId::ThemeMode => persist_value(index, &mut catalog_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut catalog_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut catalog_defaults.theme.waveforms, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::Locals => {
                let locals = &mut site_mut.manifest.locals;

                match id.setting_id {
                    // SettingId::Assets => persist_value(index, &mut locals.assets, &value),
                    SettingId::BaseUrl => persist_value(index, &mut locals.base_url, &value),
                    // SettingId::CacheOptimization => persist_value(index, &mut locals.cache_optimization, &value),
                    SettingId::CleanUrls => persist_value(index, &mut locals.clean_urls, &value),
                    SettingId::FaircampSignature => persist_value(index, &mut locals.faircamp_signature, &value),
                    // SettingId::Favicon => persist_value(index, &mut locals.favicon, &value),
                    // SettingId::Metadata => persist_value(index, &mut locals.metadata, &value),
                    SettingId::Title => persist_value(index, &mut locals.title, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::MultitrackDefaults => {
                let multitrack_defaults = &mut site_mut.manifest.defaults.multitrack;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut multitrack_defaults.copy_link, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut multitrack_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut multitrack_defaults.download_codes, &value),
                    SettingId::M3u => persist_value(index, &mut multitrack_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut multitrack_defaults.more_label, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut multitrack_defaults.streaming_quality, &value),
                    SettingId::ThemeMode => persist_value(index, &mut multitrack_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut multitrack_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut multitrack_defaults.theme.waveforms, &value),
                    SettingId::TrackNumbering => persist_value(index, &mut multitrack_defaults.track_numbering, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::TrackDefaults => {
                let track_defaults = &mut site_mut.manifest.defaults.track;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut track_defaults.copy_link, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut track_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut track_defaults.download_codes, &value),
                    SettingId::MoreLabel => persist_value(index, &mut track_defaults.more_label, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut track_defaults.streaming_quality, &value),
                    SettingId::ThemeMode => persist_value(index, &mut track_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut track_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut track_defaults.theme.waveforms, &value),
                    SettingId::TrackNumbering => persist_value(index, &mut track_defaults.track_numbering, &value),
                    _ => unimplemented!()
                }
            }
        }

        site_mut.regenerate_manifest_in_memory(context)
    };

    match gui_context.update_site(&mut mutation) {
        Ok(site) => {
            let site_data = SiteData::from(&gui_context.context, &*site);
            site_window.set_site(site_data);

            site.write_manifest_to_disk(context);
        }
        Err(err) => {
            // TODO: Handle (popup?)
            todo!()
        }
    }
}

pub fn persist_site_group<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    id: Id,
    index: i32,
    site_window: SiteWindow,
    value: SharedString
) {
    let context = &gui_context.context;

    let mut mutation = |site_group_mut: &mut SiteGroup| {
        match id.context_id {
            ContextId::ArtistDefaults => {
                let artist_defaults = &mut site_group_mut.manifest.defaults.artist;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut artist_defaults.copy_link, &value),
                    SettingId::M3u => persist_value(index, &mut artist_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut artist_defaults.more_label, &value),
                    SettingId::ThemeMode => persist_value(index, &mut artist_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut artist_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut artist_defaults.theme.waveforms, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::CatalogDefaults => {
                let catalog_defaults = &mut site_group_mut.manifest.defaults.catalog;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut catalog_defaults.copy_link, &value),
                    SettingId::M3u => persist_value(index, &mut catalog_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut catalog_defaults.more_label, &value),
                    SettingId::ThemeMode => persist_value(index, &mut catalog_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut catalog_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut catalog_defaults.theme.waveforms, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::Locals => unimplemented!(),
            ContextId::MultitrackDefaults => {
                let multitrack_defaults = &mut site_group_mut.manifest.defaults.multitrack;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut multitrack_defaults.copy_link, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut multitrack_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut multitrack_defaults.download_codes, &value),
                    SettingId::M3u => persist_value(index, &mut multitrack_defaults.m3u, &value),
                    SettingId::MoreLabel => persist_value(index, &mut multitrack_defaults.more_label, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut multitrack_defaults.streaming_quality, &value),
                    SettingId::ThemeMode => persist_value(index, &mut multitrack_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut multitrack_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut multitrack_defaults.theme.waveforms, &value),
                    SettingId::TrackNumbering => persist_value(index, &mut multitrack_defaults.track_numbering, &value),
                    _ => unimplemented!()
                }
            }
            ContextId::TrackDefaults => {
                let track_defaults = &mut site_group_mut.manifest.defaults.track;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut track_defaults.copy_link, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut track_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut track_defaults.download_codes, &value),
                    SettingId::MoreLabel => persist_value(index, &mut track_defaults.more_label, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut track_defaults.streaming_quality, &value),
                    SettingId::ThemeMode => persist_value(index, &mut track_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut track_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut track_defaults.theme.waveforms, &value),
                    SettingId::TrackNumbering => persist_value(index, &mut track_defaults.track_numbering, &value),
                    _ => unimplemented!()
                }
            }
        }

        site_group_mut.regenerate_manifest_in_memory(context)
    };

    match gui_context.update_site_group(&mut mutation, &id.source_path()) {
        Ok(site_group) => {
            let site_group_data = SiteGroupData::from(&*site_group);
            site_window.set_site_group(site_group_data);

            site_group.write_manifest_to_disk(context);
        }
        Err(err) => {
            // TODO: Handle (popup?)
            todo!()
        }
    }
}

pub fn persist_track<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    id: Id,
    index: i32,
    site_window: SiteWindow,
    value: SharedString
) {
    let context = &gui_context.context;

    let mut mutation = |track_mut: &mut Track| {
        match id.context_id {
            ContextId::Locals => {
                let locals = &mut track_mut.manifest.locals;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut locals.copy_link, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut locals.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut locals.download_codes, &value),
                    SettingId::IndexPage => persist_value(index, &mut locals.index_page, &value),
                    SettingId::More => persist_value(index, &mut locals.more, &value),
                    SettingId::MoreLabel => persist_value(index, &mut locals.more_label, &value),
                    SettingId::Offline => persist_value(index, &mut locals.offline, &value),
                    SettingId::Permalink => persist_value(index, &mut locals.permalink, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut locals.streaming_quality, &value),
                    SettingId::Synopsis => persist_value(index, &mut locals.synopsis, &value),
                    SettingId::ThemeMode => persist_value(index, &mut locals.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut locals.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut locals.theme.waveforms, &value),
                    SettingId::Title => persist_value(index, &mut locals.title, &value),
                    SettingId::TrackNumber => persist_value(index, &mut locals.track_number, &value),
                    SettingId::TrackNumbering => persist_value(index, &mut locals.track_numbering, &value),
                    SettingId::Unlisted => persist_value(index, &mut locals.unlisted, &value),
                    _ => unimplemented!()
                }
            }
            _ => unimplemented!()
        }

        track_mut.regenerate_manifest_in_memory(context)
    };

    match gui_context.update_track(&mut mutation, &id.source_path()) {
        Ok(track) => {
            let track_data = TrackData::from(&*track);
            site_window.set_track(track_data);

            track.write_manifest_to_disk(context);
        }
        Err(err) => {
            // TODO: Handle (popup?)
            todo!()
        }
    }
}

pub fn persist_track_group<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    id: Id,
    index: i32,
    site_window: SiteWindow,
    value: SharedString
) {
    let context = &gui_context.context;

    let mut mutation = |track_group_mut: &mut TrackGroup| {
        match id.context_id {
            ContextId::Locals => unimplemented!(),
            ContextId::TrackDefaults => {
                let track_defaults = &mut track_group_mut.manifest.defaults;

                match id.setting_id {
                    SettingId::CopyLink => persist_value(index, &mut track_defaults.copy_link, &value),
                    SettingId::DownloadAccess => persist_value(index, &mut track_defaults.download_access, &value),
                    SettingId::DownloadCodes => persist_value(index, &mut track_defaults.download_codes, &value),
                    SettingId::MoreLabel => persist_value(index, &mut track_defaults.more_label, &value),
                    SettingId::StreamingQuality => persist_value(index, &mut track_defaults.streaming_quality, &value),
                    SettingId::ThemeMode => persist_value(index, &mut track_defaults.theme.mode, &value),
                    SettingId::ThemeRoundCorners => persist_value(index, &mut track_defaults.theme.round_corners, &value),
                    SettingId::ThemeWaveforms => persist_value(index, &mut track_defaults.theme.waveforms, &value),
                    SettingId::TrackNumbering => persist_value(index, &mut track_defaults.track_numbering, &value),
                    _ => unimplemented!()
                }
            }
            _ => unimplemented!()
        }

        track_group_mut.regenerate_manifest_in_memory(context)
    };

    match gui_context.update_track_group(&mut mutation, &id.source_path()) {
        Ok(track_group) => {
            let track_group_data = TrackGroupData::from(&*track_group);
            site_window.set_track_group(track_group_data);

            track_group.write_manifest_to_disk(context);
        }
        Err(err) => {
            // TODO: Handle (popup?)
            todo!()
        }
    }
}

fn persist_value<S: Scoping, T: FromEditor>(
    index: i32,
    setting: &mut Setting<S, T>,
    value: &SharedString
) {
    let value = value.as_str().trim();

    if value.is_empty() {
        setting.unset(index);
    } else {
        setting.set(index, T::from_editor(value));
    }
}
