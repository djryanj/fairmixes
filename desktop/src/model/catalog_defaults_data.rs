// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    CatalogDefaultChains,
    CatalogDefaults,
    PlatformIntegration
};

use crate::{
    CatalogDefaultsData,
    ContextId,
    IdBuilder,
    OptionData,
    PodcastOptionsData,
    SettingId,
    ThemeOptionsData
};

impl CatalogDefaultsData {
    pub fn with_default_chains(
        catalog_default_chains: &CatalogDefaultChains,
        catalog_defaults: &CatalogDefaults,
        id: &IdBuilder
    ) -> CatalogDefaultsData {
        let id = id.with_context(ContextId::CatalogDefaults);

        let copy_link = OptionData::with_default_chain2(
            &catalog_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &catalog_defaults.copy_link,
            Some(true)
        );

        let m3u = OptionData::with_default_chain2(
            &catalog_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &catalog_defaults.m3u,
            Some(false)
        );

        let more_label = OptionData::with_default_chain2(
            &catalog_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &catalog_defaults.more_label,
            None
        );

        let platform_integration = OptionData::with_default_chain2(
            &catalog_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &catalog_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast = PodcastOptionsData::from_defaults(
            &id,
            &catalog_default_chains.podcast,
            &catalog_defaults.podcast,

        );
        let theme = ThemeOptionsData::from_defaults(
            &id,
            &catalog_default_chains.theme,
            &catalog_defaults.theme,

        );

        CatalogDefaultsData {
            copy_link,
            m3u,
            more_label,
            platform_integration,
            podcast,
            theme
        }
    }

    pub fn without_default_chains(
        catalog_defaults: &CatalogDefaults,
        id: &IdBuilder
    ) -> CatalogDefaultsData {
        let id = id.with_context(ContextId::CatalogDefaults);

        let copy_link = OptionData::without_default_chain2(
            id.for_setting(SettingId::CopyLink),
            &catalog_defaults.copy_link,
            Some(true)
        );

        let m3u = OptionData::without_default_chain2(
            id.for_setting(SettingId::M3u),
            &catalog_defaults.m3u,
            Some(false)
        );

        let more_label = OptionData::without_default_chain2(
            id.for_setting(SettingId::MoreLabel),
            &catalog_defaults.more_label,
            None
        );

        let platform_integration = OptionData::without_default_chain2(
            id.for_setting(SettingId::PlatformIntegration),
            &catalog_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast = PodcastOptionsData::without_default_chains(
            &id,
            &catalog_defaults.podcast
        );

        let theme = ThemeOptionsData::without_default_chains(
            &id,
            &catalog_defaults.theme
        );

        CatalogDefaultsData {
            copy_link,
            m3u,
            more_label,
            platform_integration,
            podcast,
            theme
        }
    }
}
