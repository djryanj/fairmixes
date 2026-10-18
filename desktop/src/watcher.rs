// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use notify::{
    Config,
    EventKind,
    RecommendedWatcher,
    RecursiveMode,
    Watcher
};

use faircamp_core::{GetAny, SourcePath};

use crate::GuiContext;
use crate::update;

/// Changes registered by the watcher are batched together and delegated for
/// updating only when there has been no additional change registered the
/// duration of DEBOUNCE_DELAY.
const DEBOUNCE_DELAY: Duration = Duration::from_millis(250);

/// The watcher waits for new events to arrive for the duration of
/// POLLING_INTERVAL at a time.
const POLLING_INTERVAL: Duration = Duration::from_millis(120);

/// When we update something through the graphical interface we persist the
/// changes (e.g. to a manifest) to disk, and immediately afterwards we pick
/// up our own changes through an event in the watcher. To avoid reloading
/// our own changes we register bypasses for changed directories and files on
/// such occasions.
#[derive(Debug)]
pub struct WatcherBypass {
    created: Instant,
    path: PathBuf,
    used: Option<Instant>
}

impl WatcherBypass {
    /// Filesystem events are generally not too predictable. For instance,
    /// when multiple files are copied, each copy operation might trigger one
    /// or multiple events of different types, even on the same system, in
    /// the same instant and for similar files. For this reason we do not
    /// discard bypasses after their first use – we never know which, or how
    /// many, other events we might still need to discard. Instead we
    /// register the first use and reduce the remaining validity window to a
    /// short period after the first use.
    const REUSE_VALIDITY_WINDOW: Duration = Duration::from_millis(10);

    /// The validity window ensures we only use a bypass for some time after
    /// we created it. After this we assume the events we pick up stem from
    /// external on-disk changes by the user again.
    const VALIDITY_WINDOW: Duration = Duration::from_millis(50);

    pub fn apply(&mut self, path: &Path) -> bool {
        // starts_with() matches both if the path is identical to and if the
        // path is contained within the bypass path. We match liberally like
        // this because, for instance, a directory deletion will also trigger
        // delete events for the files inside, so we associate the directory
        // bypass with the files inside as well
        if path.starts_with(&self.path) {
            self.used = Some(Instant::now());
            true
        } else {
            false
        }
    }

    /// A bypass expires when ...
    /// - the validity window after its creation has passed
    /// - the reuse validity window after its first use has passed
    pub fn expired(&self) -> bool {
        if let Some(used) = &self.used {
            used.elapsed() > WatcherBypass::REUSE_VALIDITY_WINDOW
        } else {
            self.created.elapsed() > WatcherBypass::VALIDITY_WINDOW
        }
    }

    pub fn new(path: PathBuf) -> WatcherBypass {
        let created = Instant::now();

        WatcherBypass {
            created,
            path,
            used: None
        }
    }
}

fn manifest_noop(
    gui_context: &GuiContext,
    path: &Path
) -> bool {
    enum ManifestType {
        Artist,
        Catalog,
        Defaults,
        Multitrack,
        Site,
        Track
    }

    let updated_manifest_type = if path.ends_with("artist.eno") {
        ManifestType::Artist
    } else if path.ends_with("catalog.eno") {
        ManifestType::Catalog
    } else if path.ends_with("defaults.eno") {
        ManifestType::Defaults
    } else if path.ends_with("multitrack.eno") {
        ManifestType::Multitrack
    } else if path.ends_with("site.eno") {
        ManifestType::Site
    } else if path.ends_with("track.eno") {
        ManifestType::Track
    } else {
        return false;
    };

    if let Some(parent) = path.parent() {
        let source_path = SourcePath::from_absolute_dir_path(&gui_context.context, parent);

        match gui_context.get_any(&source_path) {
            Some(GetAny::Artist(artist)) => {
                if matches!(updated_manifest_type, ManifestType::Artist) {
                    if let Ok(content) = fs::read_to_string(path) {
                        if artist.manifest.content == content {
                            return true;
                        }
                    }
                }
            }
            Some(GetAny::Catalog(catalog)) => {
                if matches!(updated_manifest_type, ManifestType::Catalog) {
                    if let Ok(content) = fs::read_to_string(path) {
                        if catalog.manifest.content == content {
                            return true;
                        }
                    }
                }
            }
            Some(GetAny::Multitrack(multitrack)) => {
                if matches!(updated_manifest_type, ManifestType::Multitrack) {
                    if let Ok(content) = fs::read_to_string(path) {
                        if multitrack.manifest.content == content {
                            return true;
                        }
                    }
                }
            }
            Some(GetAny::Site(site)) => {
                if matches!(updated_manifest_type, ManifestType::Site) {
                    if let Ok(content) = fs::read_to_string(path) {
                        if site.manifest.content == content {
                            return true;
                        }
                    }
                }
            }
            Some(GetAny::SiteGroup(site_group)) => {
                if matches!(updated_manifest_type, ManifestType::Defaults) {
                    if let Ok(content) = fs::read_to_string(path) {
                        if site_group.manifest.content == content {
                            return true;
                        }
                    }
                }
            }
            Some(GetAny::Track(track)) => {
                if matches!(updated_manifest_type, ManifestType::Track) {
                    if let Ok(content) = fs::read_to_string(path) {
                        if track.manifest.content == content {
                            return true;
                        }
                    }
                }
            }
            Some(GetAny::TrackGroup(track_group)) => {
                if matches!(updated_manifest_type, ManifestType::Defaults) {
                    if let Ok(content) = fs::read_to_string(path) {
                        if track_group.manifest.content == content {
                            return true;
                        }
                    }
                }
            }
            // Anything might be going on here
            Some(GetAny::InvalidDir(_)) |
            // There is no manifest in a valid dir
            Some(GetAny::ValidDir(_)) |
            // Probably an update inside a subdirectory of an invalid directory
            None => ()
        }
    }

    false
}

/// Watches the site directory on disk for changes (e.g. such that were
/// externally done in a file manager by the user) and triggers updates to
/// the internal site tree.
pub fn watch(
    gui_context: Arc<GuiContext>,
    watcher_bypass_receiver: Receiver<WatcherBypass>
) -> Result<(), String> {
    // Watcher initialization happens async in a new thread, so we use a
    // channel to communicate success/failure between the thread and this
    // function
    let (feedback_sender, feedback_receiver) = mpsc::channel();

    thread::spawn(move || {
        // Over this channel we receive filesystem watch events from notify
        let (watcher_sender, watcher_receiver) = mpsc::channel();

        let context = &gui_context.context;

        let mut watcher = match RecommendedWatcher::new(watcher_sender, Config::default()) {
            Ok(watcher) => watcher,
            Err(err) => {
                let message = format!("Could not initialize watcher:\n{err}");
                feedback_sender.send(Err(message)).unwrap();
                return;
            }
        };

        if let Err(err) = watcher.watch(&context.site_dir, RecursiveMode::Recursive) {
            let message = format!("Could not start watching the site directory:\n{err}");
            feedback_sender.send(Err(message)).unwrap();
            return;
        }

        // Report back to the function that initializes the watcher thread
        // that everything was initialized successfully, it can stop blocking
        // and report success to its caller.
        feedback_sender.send(Ok(())).unwrap();

        let mut last_change = Instant::now();
        let mut queue: Vec<PathBuf> = Vec::new();

        let queue_push = |
            last_change: &mut Instant,
            path: &Path,
            queue: &mut Vec<PathBuf>
        | {
            // Only queue the path if we do not already have it queued and
            // if it is not contained within a path we already have queued.
            if !queue.iter().any(|iterated| path.starts_with(iterated)) {
                // Unqueue any paths that are contained within the path we are
                // adding to the queue
                *queue = queue
                    .drain(..)
                    .filter(|iterated| !iterated.starts_with(path))
                    .collect::<Vec<PathBuf>>();

                queue.push(path.to_owned());
            }

            *last_change = Instant::now();
        };

        // TODO: Differentiate bypasses by type (create/delete/modify) to
        // be able to apply them as precisely as possible
        let mut bypasses: Vec<WatcherBypass> = Vec::new();

        loop {
            // Prune expired bypasses
            bypasses.retain(|bypass| !bypass.expired());

            match watcher_receiver.recv_timeout(POLLING_INTERVAL) {
                Ok(received) => {
                    match received {
                        Ok(event) => {
                            // Handle means we always perform an update in response to the event.
                            // Check means we perform a check (currently only for manifests) to
                            // determine if an actual change has taken place, and only perform an
                            // update if that is the case.
                            enum Action {
                                Check,
                                Handle
                            }

                            let action_option = match event.kind {
                                EventKind::Any |
                                EventKind::Create(_) |
                                EventKind::Remove(_) => Some(Action::Handle),
                                EventKind::Modify(_) => Some(Action::Check),
                                EventKind::Access(_) |
                                EventKind::Other => None,
                            };

                            if let Some(action) = action_option {
                                while let Ok(bypass) = watcher_bypass_receiver.try_recv() {
                                    bypasses.push(bypass);
                                }

                                for path in &event.paths {
                                    // Discard hidden directories and files
                                    if path.iter().any(|component| component.to_string_lossy().starts_with('.')) {
                                        continue
                                    }

                                    // Discard no-op changes to manifests. (When we write to a manifest from the
                                    // graphical user interface, this registers as a file change with the watcher,
                                    // however there is nothing to update in this case - and we can detect this
                                    // because before writing to disk we store the updated manifest content in memory
                                    // and can do a no-op check against this)
                                    if matches!(action, Action::Check) && manifest_noop(&gui_context, path) {
                                        continue;
                                    }

                                    // Discard path that has been queued for a bypass (e.g. we
                                    // just programmatically created an artist, then we register a bypass
                                    // for the new directory because we already manually added it to
                                    // the site tree - it would be a noop to process it).
                                    if bypasses.iter_mut().any(|bypass| bypass.apply(path)) {
                                        continue;
                                    }

                                    let update_path = if path == &gui_context.context.site_dir {
                                        // The event was triggered for the site directory itself, so
                                        // we directly pass the path
                                       path
                                    } else {
                                        // The event was triggered for a child of the site
                                        // directory (at any depth). If it's a file (e.g. a
                                        // manifest, audio file, image file) we update the
                                        // containing folder. If it's a folder (e.g. an artist or
                                        // track directory) we update the containing folder. In
                                        // short, we always update the containing (parent) folder
                                        // here.
                                        path.parent().unwrap()
                                    };

                                    queue_push(&mut last_change, update_path, &mut queue);
                                }
                            }
                        }
                        Err(err) => eprintln!("watch error: {err:?}")
                    }
                }
                Err(err) => {
                    match err {
                        RecvTimeoutError::Disconnected => {
                            eprintln!("Error: The event sender of our notify watcher has disconnected");
                        }
                        RecvTimeoutError::Timeout => {
                            // Perfectly fine, just means we didn't receive any watcher events
                        }
                    }
                }
            }

            if last_change.elapsed() > DEBOUNCE_DELAY {
                if !queue.is_empty() {
                    for path in queue.drain(..) {
                        gui_context.update_from_filesystem(path);
                    }

                    update(&gui_context);
                }

                last_change = Instant::now();
            }
        }
    });

    // The thread in which the watcher runs returns a single value over the
    // feedback channel – either Ok(()) for success or Err(String) containing
    // a watcher initialization error
    feedback_receiver.recv().unwrap()
}
