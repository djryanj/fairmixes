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
    SiteSettingsData,
    TrackDefaultsData,
    UnrecognizedSettingData,
    UniversalDefaultsData
};

impl SiteData {
    pub fn from(context: &Context, site: &Site) -> SiteData {
        let id_builder = IdBuilder::new(ObjectId::Site, SharedString::new());

        let display_title = site.forced_title(context).into();

        let artist_defaults = ArtistDefaultsData::without_default_chains(
            &site.manifest.settings.artist,
            &id_builder
        );

        let catalog_defaults = CatalogDefaultsData::without_default_chains(
            &site.manifest.settings.catalog,
            &id_builder
        );

        let manifest = SharedString::from(&site.manifest.content);

        let multitrack_defaults = MultitrackDefaultsData::without_default_chains(
            &id_builder,
            &site.manifest.settings.multitrack
        );

        let site_settings = SiteSettingsData::from(
            &id_builder,
            &site.manifest.settings.site
        );

        let track_defaults = TrackDefaultsData::without_default_chains(
            &id_builder,
            &site.manifest.settings.track
        );

        let unrecognized_settings = site.manifest.unrecognized_settings
            .iter()
            .enumerate()
            .map(|(index, unrecognized_setting)| {
                UnrecognizedSettingData::new(index, unrecognized_setting)
            })
            .collect::<Vec<_>>();

        let universal_defaults = UniversalDefaultsData::without_any_defaults(
            &id_builder,
            &site.manifest.settings.universal,
        );

        SiteData {
            artist_defaults,
            catalog_defaults,
            display_title,
            manifest,
            multitrack_defaults,
            site_settings,
            track_defaults,
            unrecognized_settings: ModelRc::from(Rc::new(VecModel::from(unrecognized_settings))),
            universal_defaults
        }
    }
}
