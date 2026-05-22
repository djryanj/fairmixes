// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};

use super::V2File;
use super::resolve_file_references;

#[derive(Debug)]
pub struct V2Manifest {
    pub links: Vec<String>,
    pub other: Vec<String>,
    pub v2_site_path: PathBuf
}

impl V2Manifest {
    pub fn is_empty(&self) -> bool {
        self.links.is_empty() && self.other.is_empty()
    }

    pub fn new(
        file_name: &str,
        v2_site_path: &Path
    ) -> V2Manifest {
        let v2_site_path = v2_site_path.join(file_name);

        V2Manifest {
            links: Vec::new(),
            other: Vec::new(),
            v2_site_path
        }
    }

    pub fn render(&self) -> String {
        let mut settings = Vec::new();

        if !self.links.is_empty() {
            let links = self.links
                .iter()
                .map(|link| format!("- {link}"))
                .collect::<Vec<_>>()
                .join("\n");

            let setting = format!("links:\n{links}");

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
        let v2_manifest_dir_path = self.v2_site_path.parent().unwrap();

        for link in &mut self.links {
            resolve_file_references(v2_files, v2_manifest_dir_path, link);
        }

        for other in &mut self.other {
            resolve_file_references(v2_files, v2_manifest_dir_path, other);
        }
    }
}
