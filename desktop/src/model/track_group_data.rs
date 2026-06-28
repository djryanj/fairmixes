// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel
};

use faircamp_core::TrackGroup;

use crate::{
    IdBuilder,
    ObjectId,
    TrackDefaultsData,
    TrackGroupData,
    UnrecognizedSettingData
};

impl From<&TrackGroup> for TrackGroupData {
    fn from(track_group: &TrackGroup) -> TrackGroupData {
        let dir_name = SharedString::from(track_group.dir_name());
        let manifest = SharedString::from(&track_group.manifest.content);
        let source_path = SharedString::from(track_group.source_path.filesystem_relative());

        let id_builder = IdBuilder::new(ObjectId::TrackGroup, source_path.clone());

        let track_defaults = TrackDefaultsData::with_default_chains(
            &id_builder,
            &track_group.default_chains,
            &track_group.manifest.settings
        );

        let unrecognized_settings = track_group.manifest.unrecognized_settings
            .iter()
            .enumerate()
            .map(|(index, unrecognized_setting)| {
                UnrecognizedSettingData::new(index, unrecognized_setting)
            })
            .collect::<Vec<_>>();

        TrackGroupData {
            dir_name,
            manifest,
            source_path,
            track_defaults,
            unrecognized_settings: ModelRc::from(Rc::new(VecModel::from(unrecognized_settings)))
        }
    }
}
