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
    ArtistOptionsData,
    IdBuilder,
    ObjectId,
    UnrecognizedOptionData
};

impl From<&Artist> for ArtistData {
     fn from(artist: &Artist) -> ArtistData {
        let display_name = artist.name().into();
        let source_path = SharedString::from(artist.source_path.filesystem_relative());

        let id_builder = IdBuilder::new(ObjectId::Artist, source_path.clone());

        let locals = ArtistOptionsData::from(
            &artist.default_chains,
            &artist.manifest.locals,
            &id_builder
        );

        let manifest = SharedString::from(&artist.manifest.content);

        let unrecognized_options = artist.manifest.invalid_options
            .iter()
            .map(|unrecognized_option| UnrecognizedOptionData::from(unrecognized_option))
            .collect::<Vec<_>>();

        ArtistData {
            display_name,
            locals,
            manifest,
            source_path,
            unrecognized_options: ModelRc::from(Rc::new(VecModel::from(unrecognized_options)))
        }
     }
}
