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
    UnrecognizedSettingData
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

        let unrecognized_settings = catalog.manifest.unrecognized_settings
            .iter()
            .enumerate()
            .map(|(index, unrecognized_setting)| {
                UnrecognizedSettingData::new(index, unrecognized_setting)
            })
            .collect::<Vec<_>>();

        CatalogData {
            display_title,
            locals,
            manifest,
            source_path,
            unrecognized_settings: ModelRc::from(Rc::new(VecModel::from(unrecognized_settings)))
        }
    }
}
