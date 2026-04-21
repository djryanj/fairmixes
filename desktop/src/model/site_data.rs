// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel
};

use faircamp_core::{Context, Site};

use crate::{
    ArtistDefaultsData,
    CatalogDefaultsData,
    IdBuilder,
    MultitrackDefaultsData,
    ObjectId,
    SiteData,
    SiteLanguagesData,
    SiteOptionsData,
    TrackDefaultsData,
    UnrecognizedOptionData
};

impl SiteData {
    pub fn from(context: &Context, site: &Site) -> SiteData {
        let id_builder = IdBuilder::new(ObjectId::Site, SharedString::new());

        let display_title = site.title(context).into();

        let artist_defaults = ArtistDefaultsData::without_default_chains(
            &site.manifest.defaults.artist,
            &id_builder
        );

        let catalog_defaults = CatalogDefaultsData::without_default_chains(
            &site.manifest.defaults.catalog,
            &id_builder
        );

        let manifest = SharedString::from(&site.manifest.content);

        let multitrack_defaults = MultitrackDefaultsData::without_default_chains(
            &id_builder,
            &site.manifest.defaults.multitrack
        );

        let locals = SiteOptionsData::from(
            &id_builder,
            &site.manifest.locals
        );

        let track_defaults = TrackDefaultsData::without_default_chains(
            &id_builder,
            &site.manifest.defaults.track
        );

        let unrecognized_options = site.manifest.invalid_options
            .iter()
            .map(|unrecognized_option| UnrecognizedOptionData::from(unrecognized_option))
            .collect::<Vec<_>>();

        SiteData {
            artist_defaults,
            catalog_defaults,
            display_title,
            locals,
            manifest,
            multitrack_defaults,
            track_defaults,
            unrecognized_options: ModelRc::from(Rc::new(VecModel::from(unrecognized_options)))
        }
    }
}

impl SiteLanguagesData {
    pub fn from_faircamp_translations() -> SiteLanguagesData {
        let mut labels = Vec::new();
        let mut values = Vec::new();

        for language in faircamp_translations::all_languages() {
            labels.push(language.name.into());
            values.push(language.code.into());
        }

        SiteLanguagesData {
            labels: ModelRc::from(Rc::new(VecModel::from(labels))),
            values: ModelRc::from(Rc::new(VecModel::from(values)))
        }
    }
}
