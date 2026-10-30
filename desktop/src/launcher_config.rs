// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_derive::{Deserialize, Serialize};

use crate::{EditorConfig, SiteBookmark};

#[derive(Debug, Deserialize, Serialize)]
pub struct LauncherConfig {
    /// Editor state is serialized to its own config file, hence it is
    /// excluded from being de/serialized from/to the launcher state config
    /// file. However, because EditorConfig's Default implementation delegates
    /// to its retrieve_or_initialize() method, we still automatically
    /// deserialize the editor state from its own config file when we
    /// deserialize the launcher state!
    #[serde(skip)]
    pub editor_config: Arc<Mutex<EditorConfig>>,
    pub site_bookmarks: Mutex<Vec<SiteBookmark>>
}

impl LauncherConfig {
    pub const CONFIG_DIR_NAME: &str = "faircamp";

    /// Increment the number whenever any changes are made to the structure of
    /// the LauncherConfig struct. Otherwise an old config file might be
    /// successfully deserialized into a newer config struct, potentially
    /// initializing it to an invalid state that causes undefined behavior.
    pub const CONFIG_FILE_NAME: &str = "launcher1.bincode";

    pub fn add_bookmark(&self, path: &Path) {
        {
            let mut site_bookmarks = self.site_bookmarks.lock().unwrap();

            if let Some(index) = site_bookmarks
                .iter()
                .position(|site_bookmark| site_bookmark.site_dir == path)
            {
                if index > 0 {
                    site_bookmarks.swap(index, 0);
                }
            } else {
                site_bookmarks.insert(0, SiteBookmark::from(path));
            }
        }

        self.persist();
    }

    pub fn bump_bookmark(&self, path: &Path) {
        {
            let mut site_bookmarks = self.site_bookmarks.lock().unwrap();

            let index = site_bookmarks
                .iter()
                .position(|site_bookmark| site_bookmark.site_dir == path)
                .unwrap();

            if index > 0 {
                site_bookmarks.swap(index, 0);
            }
        }

        self.persist();
    }

    pub fn language(&self) -> String {
        self.editor_config.lock().unwrap().language().to_string()
    }

    /// Persists launcher state to a hyper8/ directory in the user
    /// system's config directory.
    pub fn persist(&self) {
        if let Some(user_config_dir) = dirs::config_dir() {
            let config_dir = user_config_dir.join(LauncherConfig::CONFIG_DIR_NAME);
            let config_file = config_dir.join(LauncherConfig::CONFIG_FILE_NAME);

            let config_serialized = bincode::serialize(&self).unwrap();

            let _ = fs::create_dir(&config_dir);
            let _ = fs::write(&config_file, config_serialized);
        }
    }

    pub fn remove_bookmark(&self, path: &Path) {
        {
            let mut site_bookmarks = self.site_bookmarks.lock().unwrap();

            let index = site_bookmarks
                .iter()
                .position(|site_bookmark| site_bookmark.site_dir == path)
                .unwrap();

            site_bookmarks.remove(index);
        }

        self.persist();
    }

    pub fn retrieve_or_initialize() -> LauncherConfig {
        if let Some(user_config_dir) = dirs::config_dir() {
            let config_file = user_config_dir
                .join(LauncherConfig::CONFIG_DIR_NAME)
                .join(LauncherConfig::CONFIG_FILE_NAME);

            if let Ok(serialized) = fs::read(&config_file) {
                if let Ok(launcher_state) = bincode::deserialize(&serialized) {
                    return launcher_state;
                }
            }
        }

        let editor_config = Arc::new(Mutex::new(EditorConfig::retrieve_or_initialize()));
        let site_bookmarks = Mutex::new(Vec::new());

        LauncherConfig {
            editor_config,
            site_bookmarks
        }
    }

    pub fn set_language(&self, language: String) {
        self.editor_config.lock().unwrap().set_language(language);
    }
}
