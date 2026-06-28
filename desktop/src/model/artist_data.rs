// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel
};

use faircamp_core::Artist;

use crate::{
    ArtistData,
    ArtistSettingsData,
    IdBuilder,
    ObjectId,
    UnrecognizedSettingData
};

impl From<&Artist> for ArtistData {
     fn from(artist: &Artist) -> ArtistData {
        let display_name = artist.name().into();
        let source_path = SharedString::from(artist.source_path.filesystem_relative());

        let id_builder = IdBuilder::new(ObjectId::Artist, source_path.clone());

        let locals = ArtistSettingsData::from(
            &artist.default_chains,
            &artist.manifest.settings,
            &id_builder
        );

        let manifest = SharedString::from(&artist.manifest.content);

        let unrecognized_settings = artist.manifest.unrecognized_settings
            .iter()
            .enumerate()
            .map(|(index, unrecognized_setting)| {
                UnrecognizedSettingData::new(index, unrecognized_setting)
            })
            .collect::<Vec<_>>();

        ArtistData {
            display_name,
            locals,
            manifest,
            source_path,
            unrecognized_settings: ModelRc::from(Rc::new(VecModel::from(unrecognized_settings)))
        }
    }
}
