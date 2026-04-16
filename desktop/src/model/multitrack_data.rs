// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel
};

use faircamp_core::{Multitrack, Site};

use crate::{
    IdBuilder,
    MultitrackData,
    MultitrackOptionsData,
    ObjectId,
    TrackDefaultsData,
    UnrecognizedOptionData
};

impl MultitrackData {
    pub fn from(multitrack: &Multitrack, site: &Site) -> MultitrackData {
        let display_title = multitrack.title().into();
        let source_path = SharedString::from(multitrack.source_path.filesystem_relative());

        let derived_main_artists = multitrack.derived_main_artists(site);

        let id_builder = IdBuilder::new(ObjectId::Multitrack, source_path.clone());

        let locals = MultitrackOptionsData::with_default_chains(
            derived_main_artists,
            &id_builder,
            &multitrack.default_chains.multitrack,
            &multitrack.manifest.locals,
        );

        let manifest = SharedString::from(&multitrack.manifest.content);

        let track_defaults = TrackDefaultsData::with_default_chains(
            &id_builder,
            &multitrack.default_chains.track,
            &multitrack.manifest.defaults,
        );

        let unrecognized_options = multitrack.manifest.invalid_options
            .iter()
            .map(|unrecognized_option| UnrecognizedOptionData::from(unrecognized_option))
            .collect::<Vec<_>>();

        MultitrackData {
            display_title,
            locals,
            manifest,
            source_path,
            track_defaults,
            unrecognized_options: ModelRc::from(Rc::new(VecModel::from(unrecognized_options)))
        }
    }
}
