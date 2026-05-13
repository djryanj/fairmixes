// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel
};

use faircamp_core::Catalog;

use crate::{
    CatalogData,
    CatalogSettingsData,
    IdBuilder,
    ObjectId,
    UnrecognizedOptionData
};

impl From<&Catalog> for CatalogData {
    fn from(catalog: &Catalog) -> CatalogData {
        let display_title = catalog.title().into();
        let source_path = SharedString::from(catalog.source_path.filesystem_relative());

        let id_builder = IdBuilder::new(ObjectId::Catalog, source_path.clone());

        let locals = CatalogSettingsData::from(
            &catalog.default_chains,
            &catalog.manifest.settings,
            &id_builder
        );
        let manifest = SharedString::from(&catalog.manifest.content);

        let unrecognized_options = catalog.manifest.invalid_options
            .iter()
            .map(|unrecognized_option| UnrecognizedOptionData::from(unrecognized_option))
            .collect::<Vec<_>>();

        CatalogData {
            display_title,
            locals,
            manifest,
            source_path,
            unrecognized_options: ModelRc::from(Rc::new(VecModel::from(unrecognized_options)))
        }
    }
}
