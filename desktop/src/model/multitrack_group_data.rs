// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel
};

use faircamp_core::MultitrackGroup;

use crate::{
    IdBuilder,
    MultitrackGroupData,
    ObjectId,
    TrackDefaultsData,
    UnrecognizedOptionData
};

impl From<&MultitrackGroup> for MultitrackGroupData {
    fn from(multitrack_group: &MultitrackGroup) -> MultitrackGroupData {
        let dir_name = SharedString::from(multitrack_group.dir_name());
        let manifest = SharedString::from(&multitrack_group.manifest.content);
        let source_path = SharedString::from(multitrack_group.source_path.filesystem_relative());

        let id_builder = IdBuilder::new(ObjectId::MultitrackGroup, source_path.clone());

        let track_defaults = TrackDefaultsData::with_default_chains(
            &id_builder,
            &multitrack_group.track_defaults,
            &multitrack_group.manifest.defaults
        );

        let unrecognized_options = multitrack_group.manifest.invalid_options
            .iter()
            .map(|unrecognized_option| UnrecognizedOptionData::from(unrecognized_option))
            .collect::<Vec<_>>();

        MultitrackGroupData {
            dir_name,
            manifest,
            source_path,
            track_defaults,
            unrecognized_options: ModelRc::from(Rc::new(VecModel::from(unrecognized_options)))
        }
    }
}
