// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};
use std::ops::Deref;
use std::sync::Arc;

use slug::slugify;

use crate::{
    Artist,
    Catalog,
    Multitrack,
    Track
};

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
    Catalog {
        catalog: Arc<Catalog>,
        permalink: Permalink
    },
    Multitrack {
        multitrack: Arc<Multitrack>,
        permalink: Permalink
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
        if let Err(valid_suggestion) = Permalink::validate(value) {
            Err(valid_suggestion)
        } else {
            Ok(Permalink {
                generated: false,
                value: value.to_string()
            })
        }
    }

    /// Pass a pre-validated permalink, otherwise this will panic.
    pub fn new_unchecked(value: &str) -> Permalink {
        if value
            .chars()
            .all(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            Permalink {
                generated: false,
                value: value.to_string()
            }
        } else {
            panic!("Invalid permalink passed to Permalink::new_unchecked");
        }
    }

    pub fn extend(mut self, extension: Permalink) -> Permalink {
        self.value.push('-');
        self.value.push_str(&extension.value);
        self
    }

    /// Err(String), when returned, indicates an acceptable variant that can
    /// be suggested to the user
    pub fn validate(value: &str) -> Result<(), String> {
        // TODO: We allow upper case in permalinks here? (should we?)
        if value
            .chars()
            .all(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            Ok(())
        } else {
            let slugified = slugify(value);

            if slugified.is_empty() {
                Err(String::from("permalink-example"))
            } else {
                Err(slugified)
            }
        }
    }
}

impl Deref for Permalink {
    type Target = str;

    fn deref(&self) -> &str {
        &self.value
    }
}

impl Display for Permalink {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.value)
    }
}

impl PermalinkUsage {
    pub fn as_string(&self) -> String {
        match self {
            PermalinkUsage::Artist { artist, permalink } => {
                let artist_dir = artist.source_path.filesystem_relative();
                let generated_or_assigned = permalink.generated_or_assigned_str();
                let name = artist.name();
                let value = &permalink.value;

                format!("The artist '{name}' from directory '{artist_dir}' also has the {generated_or_assigned} permalink '{value}'")
            }
            PermalinkUsage::Catalog { catalog, permalink } => {
                let catalog_dir = catalog.source_path.filesystem_relative();
                let generated_or_assigned = permalink.generated_or_assigned_str();
                let name = catalog.title();
                let value = &permalink.value;

                format!("The catalog '{name}' from directory '{catalog_dir}' also has the {generated_or_assigned} permalink '{value}'")
            }
            PermalinkUsage::Multitrack { multitrack, permalink } => {
                let generated_or_assigned = permalink.generated_or_assigned_str();
                let multitrack_dir = multitrack.source_path.filesystem_relative();
                let title = multitrack.title();
                let value = &permalink.value;

                format!("The multitrack release '{title}' from directory '{multitrack_dir}' also has the {generated_or_assigned} permalink '{value}'")
            }
            PermalinkUsage::Track { permalink, track } => {
                let generated_or_assigned = permalink.generated_or_assigned_str();
                let track_path = track.source_path.filesystem_relative();
                let title = track.title();
                let value = &permalink.value;

                format!("The track '{title}' at path '{track_path}' also has the {generated_or_assigned} permalink '{value}'")
            }
        }
    }
}
