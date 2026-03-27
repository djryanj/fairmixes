// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::thread;
use std::time::{Duration, Instant};

use notify::{
    Config,
    EventKind,
    RecommendedWatcher,
    RecursiveMode,
    Watcher
};

use faircamp_core::{
    GetAny,
    Reporter,
    SourcePath
};

use crate::GuiContext;
use crate::update;

/// When we update something through the graphical interface we persist the
/// changes (e.g. to a manifest) to disk, and immediately afterwards we pick
/// up our own changes through an event in the watcher. To avoid re-reading
/// our own changes we register a bypass for each changed file in such
/// occasions. However, if (for whichever reason) our bypass does not get
/// used in the period specified by the BYPASS_VALIDITY_WINDOW, we invalidate
/// the bypass (because after that the changes we pick up might be coming
/// from the user again).
const BYPASS_VALIDITY_WINDOW: Duration = Duration::from_millis(50);

/// Changes registered by the watcher are batched together and delegated for
/// updating only when there has been no additional change registered the
/// duration of DEBOUNCE_DELAY.
const DEBOUNCE_DELAY: Duration = Duration::from_millis(250);

/// The watcher waits for new events to arrive for the duration of
/// POLLING_INTERVAL at a time.
const POLLING_INTERVAL: Duration = Duration::from_millis(120);

#[derive(Debug)]
pub struct WatcherBypass {
    created: Instant,
    path: PathBuf
}

impl WatcherBypass {
    pub fn new(path: PathBuf) -> WatcherBypass {
        let created = Instant::now();

        WatcherBypass {
            created,
            path
        }
    }
}

fn manifest_noop<R: Reporter + 'static>(
    gui_context: &GuiContext<R>,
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
            Some(GetAny::MultitrackGroup(multitrack_group)) => {
                if matches!(updated_manifest_type, ManifestType::Defaults) {
                    if let Ok(content) = fs::read_to_string(path) {
                        if multitrack_group.manifest.content == content {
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
pub fn watch<R: Reporter + 'static>(
    gui_context: Arc<GuiContext<R>>,
    watcher_bypass_receiver: Receiver<WatcherBypass>
) {
    thread::spawn(move || {
        let (sender, receiver) = mpsc::channel();

        let context = &gui_context.context;

        let mut watcher = RecommendedWatcher::new(sender, Config::default()).unwrap();
        watcher.watch(&context.site_dir, RecursiveMode::Recursive).unwrap();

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

        let mut bypasses = Vec::new();

        loop {
            if let Ok(received) = receiver.recv_timeout(POLLING_INTERVAL) {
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

                                // Discard paths that have been queued for a one-time bypass (e.g. we just programmatically
                                // created an artist, then we send a bypass for the new directory because we already manually
                                // added it to the site tree - it would be a noop to process it).
                                if let Some(bypass_index) = bypasses
                                    .iter()
                                    .position(|bypass| bypass.path == *path)
                                {
                                    let bypass = bypasses.swap_remove(bypass_index);
                                    if bypass.created.elapsed() < BYPASS_VALIDITY_WINDOW {
                                        continue;
                                    }
                                }

                                // If it's a file (e.g. a manifest, audio file, image file) we update the containing folder.
                                // If it's a folder (e.g. an artist or track directory) we update the containing folder.
                                // In short, we always update the containing (parent) folder.
                                if let Some(parent) = path.parent() {
                                    queue_push(&mut last_change, parent, &mut queue);
                                }
                            }
                        }
                    }
                    Err(err) => eprintln!("watch error: {err:?}")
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
}
