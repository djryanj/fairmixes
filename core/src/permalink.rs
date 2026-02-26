// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use slug::slugify;

use crate::{Artist, Release, Track};

#[derive(Clone, Debug)]
pub struct Permalink {
    pub generated: bool,
    pub value: String
}

pub enum PermalinkUsage {
    Artist {
        artist: Arc<Artist>,
        permalink: Permalink
    },
    Release {
        permalink: Permalink,
        release: Arc<Release>
    },
    Track {
        permalink: Permalink,
        track: Arc<Track>
    }
}

impl Permalink {
    pub fn generate(arbitrary_string: &str) -> Permalink {
        Permalink {
            generated: true,
            value: slugify(arbitrary_string)
        }
    }

    pub fn generated_or_assigned_str(&self) -> &str {
        if self.generated { "auto-generated" } else { "user-assigned" }
    }

    pub fn new(value: &str) -> Result<Permalink, String> {
        let slugified = slugify(value);

        if value == slugified {
            Ok(Permalink {
                generated: false,
                value: value.to_string()
            })
        } else {
            let message = format!("'{value}' is not a valid permalink, an allowed version would be '{slugified}'");
            Err(message)
        }
    }

    pub fn extend(mut self, extension: Permalink) -> Permalink {
        self.value.push('-');
        self.value.push_str(&extension.value);
        self
    }
}

impl PermalinkUsage {
    pub fn as_string(&self) -> String {
        match self {
            PermalinkUsage::Artist { artist, permalink } => {
                let generated_or_assigned = permalink.generated_or_assigned_str();
                let name = artist.name();
                let value = &permalink.value;

                format!("The artist '{name}' also has the {generated_or_assigned} permalink '{value}'")
            }
            PermalinkUsage::Release { permalink, release } => {
                let generated_or_assigned = permalink.generated_or_assigned_str();
                let release_dir = release.source_dir.filesystem_relative();
                let title = release.title();
                let value = &permalink.value;

                format!("The release '{title}' from directory '{release_dir}' also has the {generated_or_assigned} permalink '{value}'")
            }
            PermalinkUsage::Track { permalink, track } => {
                let generated_or_assigned = permalink.generated_or_assigned_str();
                let release_dir = track.source_dir.filesystem_relative();
                let title = track.title();
                let value = &permalink.value;

                format!("The track '{title}' from directory '{release_dir}' also has the {generated_or_assigned} permalink '{value}'")
            }
        }
    }
}
