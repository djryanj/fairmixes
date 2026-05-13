// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;

use slint::{
    ModelRc,
    SharedString,
    VecModel
};

use faircamp_core::SiteGroup;

use crate::{
    ArtistDefaultsData,
    CatalogDefaultsData,
    IdBuilder,
    MultitrackDefaultsData,
    ObjectId,
    SiteGroupData,
    TrackDefaultsData,
    UnrecognizedOptionData,
    UniversalSettingsData
};

impl From<&SiteGroup> for SiteGroupData {
    fn from(site_group: &SiteGroup) -> SiteGroupData {
        let dir_name = site_group.dir_name().into();
        let manifest = SharedString::from(&site_group.manifest.content);
        let source_path = SharedString::from(site_group.source_path.filesystem_relative());

        let id_builder = IdBuilder::new(ObjectId::SiteGroup, source_path.clone());

        let artist_defaults = ArtistDefaultsData::with_default_chains(
            &site_group.default_chains.artist,
            &site_group.manifest.settings.artist,
            &id_builder
        );

        let catalog_defaults = CatalogDefaultsData::with_default_chains(
            &site_group.default_chains.catalog,
            &site_group.manifest.settings.catalog,
            &id_builder
        );

        let multitrack_defaults = MultitrackDefaultsData::with_default_chains(
            &id_builder,
            &site_group.default_chains.multitrack,
            &site_group.manifest.settings.multitrack
        );

        let track_defaults = TrackDefaultsData::with_default_chains(
            &id_builder,
            &site_group.default_chains.track,
            &site_group.manifest.settings.track
        );

        let unrecognized_options = site_group.manifest.invalid_options
            .iter()
            .map(|unrecognized_option| UnrecognizedOptionData::from(unrecognized_option))
            .collect::<Vec<_>>();

        let universal_defaults = UniversalSettingsData::without_any_defaults(
            &id_builder,
            &site_group.manifest.settings.universal,
        );

        SiteGroupData {
            artist_defaults,
            catalog_defaults,
            dir_name,
            manifest,
            multitrack_defaults,
            source_path,
            track_defaults,
            unrecognized_options: ModelRc::from(Rc::new(VecModel::from(unrecognized_options))),
            universal_defaults
        }
    }
}
