// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::mpsc::channel;

use chrono::{DateTime, Utc};
use indoc::formatdoc;
use slint::Weak;

use faircamp_core::{
    Artist,
    Cache,
    Catalog,
    Context,
    GetAny,
    Multitrack,
    Processing,
    Site,
    SiteGroup,
    SiteSubdir,
    SourcePath,
    Track,
    TrackGroup,
    UpdateError
};
use faircamp_core::server;
use faircamp_renderer::Stats;

use crate::{
    EditorConfig,
    EditorWindow,
    GuiReporterSender,
    WatcherBypass
};
use crate::popup;

pub struct GuiContext {
    pub cache: Mutex<Cache>,
    pub context: Context,
    pub editor_config: Arc<Mutex<EditorConfig>>,
    pub editor_window_weak: Weak<EditorWindow>,
    pub last_build: Mutex<Option<LastBuild>>,
    pub processing: Processing<GuiReporterSender>,
    preview_server_url: Mutex<Option<String>>,
    site: Mutex<Arc<Site>>,
    pub watcher_bypass_sender: Sender<WatcherBypass>
}

pub struct LastBuild {
    pub duration: f32,
    pub invocation_time: DateTime<Utc>,
    pub server_required: bool,
    pub stats: Stats
}

impl GuiContext {
    // Send a temporary ignore memo to the watcher thread via mpsc channel, so
    // that a modified or newly created file/directory (the passed path) does
    // not trigger a (noop) update
    pub fn bypass_watcher(&self, path: PathBuf) {
        let watcher_bypass = WatcherBypass::new(path.clone());

        if let Err(err) = self.watcher_bypass_sender.send(watcher_bypass) {
            let path_display = path.display();
            eprintln!("Watcher bypass for {path_display} could not be sent to the watcher thread.\n{err}");
        }
    }

    /// Get the object at the given source_path (artist, catalog, etc.,
    /// whatever it may be)
    pub fn get_any(&self, source_path: &SourcePath) -> Option<GetAny> {
        let site = self.site_ref();

        if source_path.is_root_path() {
            Some(GetAny::Site(site))
        } else {
            site.get_any(source_path)
        }
    }

    /// Returns a mutable [Site] clone of the site tree root, allowing to
    /// build an updated version of the site tree (without keeping a lock on
    /// it in the meanwhile) that can later be commited by replacing the
    /// `Arc<Site>` contained within [GuiContext].
    pub fn get_site_mut(&self) -> Site {
        (**(self.site.lock().unwrap())).clone()
    }

    pub fn new(
        cache: Mutex<Cache>,
        context: Context,
        editor_config: Arc<Mutex<EditorConfig>>,
        editor_window_weak: Weak<EditorWindow>,
        processing: Processing<GuiReporterSender>,
        site: Arc<Site>
    ) -> (GuiContext, Receiver<WatcherBypass>) {
        let (watcher_bypass_sender, watcher_bypass_receiver) = channel();
        let site = Mutex::new(site);

        let gui_context = GuiContext {
            cache,
            context,
            editor_config,
            editor_window_weak,
            last_build: Mutex::new(None),
            preview_server_url: Mutex::new(None),
            processing,
            site,
            watcher_bypass_sender
        };

        (gui_context, watcher_bypass_receiver)
    }

    pub fn preview_server_url(&self) -> Option<String> {
        self.preview_server_url.lock().unwrap().clone()
    }

    /// Replace the immutable `Arc<Catalog>`, updating the site tree to a new
    /// version.
    pub fn replace_site(&self, site_new: Site) {
        *self.site.lock().unwrap() = Arc::new(site_new);
    }

    pub fn register_last_build(
        &self,
        invocation_time: DateTime<Utc>,
        server_required: bool,
        stats: Stats
    ) {
        let duration = Utc::now()
            .signed_duration_since(invocation_time)
            .as_seconds_f32();

        let last_build = LastBuild {
            duration,
            invocation_time,
            server_required,
            stats
        };

        self.last_build.lock().unwrap().replace(last_build);
    }

    /// Briefly acquires exclusive access to the site mutex to return a
    /// freely movable/usable reference to the site
    pub fn site_ref(&self) -> Arc<Site> {
        self.site.lock().unwrap().clone()
    }

    pub fn start_preview_server(&self) -> Result<String, String> {
        // Potentially make these configurable through the graphical editor
        // settings at some point
        let ip = None;
        let port = None;

        let build_dir_moving = self.context.build_dir.clone();

        match server::serve_preview(&build_dir_moving, ip, port) {
            Ok(url) => {
                *self.preview_server_url.lock().unwrap() = Some(url.clone());
                Ok(url)
            }
            Err(err) => Err(err)
        }
    }

    pub fn update_artist(
        &self,
        mutation: &mut impl FnMut(&mut Artist) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Result<Arc<Artist>, UpdateError> {
        let mut site_mut = self.get_site_mut();

        for site_subdir in site_mut.dirs.iter_mut() {
            if let Some(update) = site_subdir.update_artist(mutation, source_path) {
                self.replace_site(site_mut);
                return update;
            }
        }

        Err(UpdateError::NotFound)
    }

    pub fn update_catalog(
        &self,
        mutation: &mut impl FnMut(&mut Catalog) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Result<Arc<Catalog>, UpdateError> {
        let mut site_mut = self.get_site_mut();

        for site_subdir in site_mut.dirs.iter_mut() {
            if let Some(update) = site_subdir.update_catalog(mutation, source_path) {
                self.replace_site(site_mut);
                return update;
            }
        }

        Err(UpdateError::NotFound)
    }

    /// We expect a folder here always (as passed path). This can be the site
    /// directory itself, or any folder contained inside at any depth.
    pub fn update_from_filesystem(&self, path: PathBuf) {
        // TODO: With the change from source_dir to source_path we can eventually,
        // slowly look into migrating to more granular updates, e.g. just re-reading
        // the manifest (vs. the entire containing directory)

        // TODO: Do we need to (dunce::)canonicalize the path (as we do with
        // context.site_dir?) to avoid edge-casey mismatches?
        let source_path = SourcePath::from_absolute_dir_path(&self.context, &path);

        let site_new = if source_path.is_root_path() {
            match Site::read(
                &self.cache,
                &self.context,
                &self.processing
            ) {
                Ok(site) => site,
                Err(err) => {
                    let message = formatdoc!("
                        Error while reading updates in the site directory:
                        {err}

                        This might have been caused by the site directory and/or cache directory
                        having been moved or having become inaccessible. As the application state
                        is now partially invalid, it is recommended to close and re-open the editor,
                        ensuring that all relevant directories are (permanently) accessible.
                    ");

                    popup::spawn_from_side_thread(message);
                    return;
                }
            }
        } else {
            let mut site_mut = self.get_site_mut();

            if source_path.is_direct_descendant_of(&SourcePath::root_path()) {
                // Add/replace direct subdir

                let site_subdir_new = match SiteSubdir::read(
                    &self.cache,
                    &self.context,
                    &self.context.site_dir.join(source_path.filesystem_relative()),
                    &self.processing,
                    site_mut.outgoing_default_chains()
                ) {
                    Ok(site_subdir) => site_subdir,
                    Err(err) => {
                        let message = formatdoc!("
                            Error while reading updates in the site directory:
                            {err}

                            This might have been caused by the site directory and/or cache directory
                            having been moved or having become inaccessible. As the application state
                            is now partially invalid, it is recommended to close and re-open the editor,
                            ensuring that all relevant directories are (permanently) accessible.
                        ");

                        popup::spawn_from_side_thread(message);
                        return;
                    }
                };

                if let Some(index) = site_mut.dirs
                    .iter()
                    .position(|site_subdir| *site_subdir.source_path() == source_path)
                {
                    site_mut.dirs[index] = site_subdir_new;
                } else {
                    site_mut.dirs.push(site_subdir_new);
                }
            } else {
                // Update deeper down

                if let Some(site_subdir_mut) = site_mut.dirs
                    .iter_mut()
                    .find(|site_subdir| source_path.starts_with(site_subdir.source_path()))
                {
                    let result = site_subdir_mut.update_descendant_from_filesystem(
                        &self.cache,
                        &self.context,
                        &self.processing,
                        &source_path
                    );

                    if let Err(err) = result {
                        let message = formatdoc!("
                            Error while reading updates in the site directory:
                            {err}

                            This might have been caused by the site directory and/or cache directory
                            having been moved or having become inaccessible. As the application state
                            is now partially invalid, it is recommended to close and re-open the editor,
                            ensuring that all relevant directories are (permanently) accessible.
                        ");

                        popup::spawn_from_side_thread(message);
                        return;
                    }
                } else {
                    // Update occured in a subdir of a dir we don't even know
                    // about, it's unclear how this would even come about, so
                    // we can probably ignore it (likely an unreachable
                    // condition)
                }
            }

            site_mut
        };

        self.replace_site(site_new);
    }

    pub fn update_multitrack(
        &self,
        mutation: &mut impl FnMut(&mut Multitrack) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Result<Arc<Multitrack>, UpdateError> {
        let mut site_mut = self.get_site_mut();

        for site_subdir in site_mut.dirs.iter_mut() {
            if let Some(update) = site_subdir.update_multitrack(mutation, source_path) {
                self.replace_site(site_mut);
                return update;
            }
        }

        Err(UpdateError::NotFound)
    }

    pub fn update_site(
        &self,
        mutation: &mut impl FnMut(&mut Site) -> Result<(), UpdateError>
    ) -> Result<Arc<Site>, UpdateError> {
        let mut site_mut = self.get_site_mut();

        mutation(&mut site_mut)?;

        let outgoing_default_chains = site_mut.outgoing_default_chains();

        for site_subdir in site_mut.dirs.iter_mut() {
            site_subdir.propagate_default_chains(&outgoing_default_chains);
        }

        let site = Arc::new(site_mut);

        *self.site.lock().unwrap() = Arc::clone(&site);

        Ok(site)
    }

    pub fn update_site_group(
        &self,
        mutation: &mut impl FnMut(&mut SiteGroup) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Result<Arc<SiteGroup>, UpdateError> {
        let mut site_mut = self.get_site_mut();

        for site_subdir in site_mut.dirs.iter_mut() {
            if let Some(update) = site_subdir.update_site_group(mutation, source_path) {
                self.replace_site(site_mut);
                return update;
            }
        }

        Err(UpdateError::NotFound)
    }

    pub fn update_track(
        &self,
        mutation: &mut impl FnMut(&mut Track) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Result<Arc<Track>, UpdateError> {
        let mut site_mut = self.get_site_mut();

        for site_subdir in site_mut.dirs.iter_mut() {
            if let Some(update) = site_subdir.update_track(
                &self.context,
                mutation,
                source_path
            ) {
                self.replace_site(site_mut);
                return update;
            }
        }

        Err(UpdateError::NotFound)
    }

    pub fn update_track_group(
        &self,
        mutation: &mut impl FnMut(&mut TrackGroup) -> Result<(), UpdateError>,
        source_path: &SourcePath
    ) -> Result<Arc<TrackGroup>, UpdateError> {
        let mut site_mut = self.get_site_mut();

        for site_subdir in site_mut.dirs.iter_mut() {
            if let Some(update) = site_subdir.update_track_group(mutation, source_path) {
                self.replace_site(site_mut);
                return update;
            }
        }

        Err(UpdateError::NotFound)
    }
}
