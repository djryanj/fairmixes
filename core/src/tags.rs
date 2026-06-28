// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_derive::{Deserialize, Serialize};

use crate::SourceHash;

mod retag;
mod tag_agenda;
mod tag_defaults;
mod tag_mapping;
mod tag_mode;
mod tag_settings;

pub use retag::Retag;
pub use tag_agenda::TagAgenda;
pub use tag_defaults::{TagDefaultChains, TagDefaults};
pub use tag_mapping::TagMapping;
pub use tag_mode::TagMode;
pub use tag_settings::TagSettings;

/// This is the final mapping of a cover image to be embedded into an output audio file.
/// It only stores a source hash without any path information because faircamp anyway
/// knows from where to get the cover image (= from the multitrack struct).
#[derive(Clone, Debug, Deserialize, Hash, PartialEq, Serialize)]
pub enum ImageEmbed {
    Copy,
    Write(SourceHash)
}
