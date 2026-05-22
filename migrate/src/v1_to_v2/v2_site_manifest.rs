// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use super::V2File;
use super::resolve_file_references;

#[derive(Debug)]
pub struct V2SiteManifest {
    pub assets: Vec<String>,
    pub metadata: Vec<String>,
    pub other: Vec<String>
}

impl V2SiteManifest {
    pub fn is_empty(&self) -> bool {
        self.assets.is_empty() &&
        self.metadata.is_empty() &&
        self.other.is_empty()
    }

    pub fn new() -> V2SiteManifest {
        V2SiteManifest {
            assets: Vec::new(),
            metadata: Vec::new(),
            other: Vec::new()
        }
    }

    pub fn render(&self) -> String {
        let mut settings = Vec::new();

        if !self.assets.is_empty() {
            let assets = self.assets
                .iter()
                .map(|asset| format!("- {asset}"))
                .collect::<Vec<_>>()
                .join("\n");

            let setting = format!("assets:\n{assets}");

            settings.push(setting);
        }

        if !self.metadata.is_empty() {
            let metadata = self.metadata
                .iter()
                .map(|string| string.as_str())
                .collect::<Vec<_>>()
                .join("\n");

            let setting = format!("-- metadata\n{metadata}\n-- metadata");

            settings.push(setting);
        }

        for setting in &self.other {
            settings.push(setting.clone());
        }

        settings.join("\n\n")
    }

    pub fn resolve_file_references(
        &mut self,
        v2_files: &Vec<V2File>
    ) {
        let v2_manifest_dir_path = Path::new("");

        for asset in &mut self.assets {
            resolve_file_references(v2_files, v2_manifest_dir_path, asset);
        }

        for metadata in &mut self.metadata {
            resolve_file_references(v2_files, v2_manifest_dir_path, metadata);
        }

        for other in &mut self.other {
            resolve_file_references(v2_files, v2_manifest_dir_path, other);
        }
    }
}
