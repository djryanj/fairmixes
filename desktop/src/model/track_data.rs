// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel
};

use faircamp_core::Track;

use crate::{
    IdBuilder,
    ObjectId,
    TrackData,
    TrackSettingsData,
    UnrecognizedOptionData
};

impl From<&Track> for TrackData {
    fn from(track: &Track) -> TrackData {
        let display_title = track.title().into();
        let source_path = SharedString::from(track.source_path.filesystem_relative());

        let id_builder = IdBuilder::new(ObjectId::Track, source_path.clone());

        let tag_meta = track.audio_view
            .as_ref()
            .map(|audio_view| &audio_view.tag_meta);

        let locals = TrackSettingsData::from_options(
            &id_builder,
            tag_meta,
            &track.default_chains,
            &track.manifest.settings
        );

        let manifest = SharedString::from(&track.manifest.content);

        let unrecognized_options = track.manifest.invalid_options
            .iter()
            .map(|unrecognized_option| UnrecognizedOptionData::from(unrecognized_option))
            .collect::<Vec<_>>();

        TrackData {
            display_title,
            locals,
            manifest,
            source_path,
            unrecognized_options: ModelRc::from(Rc::new(VecModel::from(unrecognized_options)))
        }
    }
}
