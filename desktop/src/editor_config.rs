// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;

use serde_derive::{Deserialize, Serialize};

use crate::NavigationMode;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EditorConfig {
    font_size: Option<f32>,
    language: String,
    navigation_mode: NavigationModeSerde
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub enum NavigationModeSerde {
    Flat,
    Tree
}

impl EditorConfig {
    pub const DIR_NAME: &str = "faircamp";

    /// Increment the number whenever any changes are made to the structure of
    /// the LauncherConfig struct. Otherwise an old config file might be
    /// successfully deserialized into a newer config struct, potentially
    /// initializing it to an invalid state that causes undefined behavior.
    pub const FILE_NAME: &str = "editor1.bincode";

    pub fn font_size(&self) -> &Option<f32> {
        &self.font_size
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn navigation_mode(&self) -> NavigationModeSerde {
        self.navigation_mode
    }

    /// Retrieves the editor state from the faircamp/ directory in the user
    /// system's config directory (or initializes a default state).
    pub fn retrieve_or_initialize() -> EditorConfig {
        if let Some(user_config_dir) = dirs::config_dir() {
            let config_file = user_config_dir
                .join(EditorConfig::DIR_NAME)
                .join(EditorConfig::FILE_NAME);

            if let Ok(serialized) = fs::read(&config_file) {
                if let Ok(editor_state) = bincode::deserialize(&serialized) {
                    return editor_state;
                }
            }
        }

        let font_size = None;
        let language = String::from("en");
        let navigation_mode = NavigationModeSerde::Flat;

        EditorConfig {
            font_size,
            language,
            navigation_mode
        }
    }

    /// Persists launcher configuration to the faircamp/ directory in the user
    /// system's config directory.
    pub fn persist(&self) {
        if let Some(user_config_dir) = dirs::config_dir() {
            let config_dir = user_config_dir.join(EditorConfig::DIR_NAME);
            let config_file = config_dir.join(EditorConfig::FILE_NAME);

            let config_serialized = bincode::serialize(&self).unwrap();

            let _ = fs::create_dir(&config_dir);
            let _ = fs::write(&config_file, config_serialized);
        }
    }

    pub fn set_font_size(&mut self, font_size: Option<f32>) {
        self.font_size = font_size;
        self.persist();
    }

    pub fn set_language(&mut self, language: String) {
        self.language = language;
        self.persist();
    }

    pub fn set_navigation_mode(&mut self, navigation_mode: NavigationMode) {
        self.navigation_mode = navigation_mode.into();
        self.persist();
    }
}

impl Default for EditorConfig {
    fn default() -> EditorConfig {
        EditorConfig::retrieve_or_initialize()
    }
}

impl From<NavigationMode> for NavigationModeSerde {
    fn from(navigation_mode: NavigationMode) -> NavigationModeSerde {
        match navigation_mode {
            NavigationMode::Flat => NavigationModeSerde::Flat,
            NavigationMode::Tree => NavigationModeSerde::Tree
        }
    }
}

impl Into<NavigationMode> for NavigationModeSerde {
    fn into(self) -> NavigationMode {
        match self {
            NavigationModeSerde::Flat => NavigationMode::Flat,
            NavigationModeSerde::Tree => NavigationMode::Tree
        }
    }
}
