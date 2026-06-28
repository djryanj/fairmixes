// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel
};

use faircamp_core::{Multitrack, Origin, Site};

use crate::{
    IdBuilder,
    MultitrackData,
    MultitrackSettingsData,
    ObjectId,
    TrackDefaultsData,
    UnrecognizedSettingData,
    UniversalDefaultsData
};

impl MultitrackData {
    pub fn from(multitrack: &Multitrack, site: &Site) -> MultitrackData {
        let display_title = multitrack.title().into();
        let source_path = SharedString::from(multitrack.source_path.filesystem_relative());

        let derived_artists = multitrack.derived_artists(site);
        let derived_title = multitrack.derived_title();

        let id_builder = IdBuilder::new(ObjectId::Multitrack, source_path.clone());

        let mut setting_default_chains = multitrack.default_chains.multitrack.clone();

        // Multitracks are the only objects in the site that apply
        // (universal) defaults to themselves, therefore we need to merge
        // these into the default chain that we pass for the
        // (local) multitrack settings
        setting_default_chains.push_universal_defaults(
            &multitrack.manifest.settings.universal,
            &Origin::Multitrack(multitrack.source_path.clone())
        );

        let locals = MultitrackSettingsData::with_default_chains(
            derived_artists,
            derived_title,
            &id_builder,
            &setting_default_chains,
            &multitrack.manifest.settings.multitrack,
        );

        let manifest = SharedString::from(&multitrack.manifest.content);

        let track_defaults = TrackDefaultsData::with_default_chains(
            &id_builder,
            &multitrack.default_chains.track,
            &multitrack.manifest.settings.track,
        );

        let unrecognized_settings = multitrack.manifest.unrecognized_settings
            .iter()
            .enumerate()
            .map(|(index, unrecognized_setting)| {
                UnrecognizedSettingData::new(index, unrecognized_setting)
            })
            .collect::<Vec<_>>();

        let universal_settings = UniversalDefaultsData::without_any_defaults(
            &id_builder,
            &multitrack.manifest.settings.universal,
        );

        MultitrackData {
            display_title,
            locals,
            manifest,
            source_path,
            track_defaults,
            unrecognized_settings: ModelRc::from(Rc::new(VecModel::from(unrecognized_settings))),
            universal_settings
        }
    }
}
