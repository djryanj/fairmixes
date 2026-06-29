// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    CatalogDefaultChains,
    CatalogDefaults,
    EnabledBool,
    Feeds,
    PlatformIntegration,
    YesBool
};

use crate::{
    CatalogDefaultsData,
    ContextId,
    IdBuilder,
    OptionData,
    PodcastSettingsData,
    SettingId,
    ThemeSettingsData
};

use super::default_more_label;

impl CatalogDefaultsData {
    pub fn with_default_chains(
        catalog_default_chains: &CatalogDefaultChains,
        catalog_defaults: &CatalogDefaults,
        id: &IdBuilder
    ) -> CatalogDefaultsData {
        let id = id.with_context(ContextId::CatalogDefaults);

        let copy_link = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &catalog_defaults.copy_link,
            Some(EnabledBool::Enabled)
        );

        let discoverable = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.discoverable,
            id.for_setting(SettingId::Discoverable),
            &catalog_defaults.discoverable,
            Some(YesBool::Yes)
        );

        let feeds = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.feeds,
            id.for_setting(SettingId::Feeds),
            &catalog_defaults.feeds,
            Some(Feeds::default())
        );

        let local_page = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.local_page,
            id.for_setting(SettingId::LocalPage),
            &catalog_defaults.local_page,
            Some(YesBool::Yes)
        );

        let m3u = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &catalog_defaults.m3u,
            Some(EnabledBool::Disabled)
        );

        let more_label = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &catalog_defaults.more_label,
            Some(default_more_label())
        );

        let platform_integration = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &catalog_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast = PodcastSettingsData::from_defaults(
            &id,
            &catalog_default_chains.podcast,
            &catalog_defaults.podcast,

        );

        let theme = ThemeSettingsData::from_defaults(
            &id,
            &catalog_default_chains.theme,
            &catalog_defaults.theme,

        );

        CatalogDefaultsData {
            copy_link,
            discoverable,
            feeds,
            local_page,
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

        let copy_link = OptionData::with_system_default(
            id.for_setting(SettingId::CopyLink),
            &catalog_defaults.copy_link,
            Some(EnabledBool::Enabled)
        );

        let discoverable = OptionData::with_system_default(
            id.for_setting(SettingId::Discoverable),
            &catalog_defaults.discoverable,
            Some(YesBool::Yes)
        );

        let feeds = OptionData::with_system_default(
            id.for_setting(SettingId::Feeds),
            &catalog_defaults.feeds,
            Some(Feeds::default())
        );

        let local_page = OptionData::with_system_default(
            id.for_setting(SettingId::LocalPage),
            &catalog_defaults.local_page,
            Some(YesBool::Yes)
        );

        let m3u = OptionData::with_system_default(
            id.for_setting(SettingId::M3u),
            &catalog_defaults.m3u,
            Some(EnabledBool::Disabled)
        );

        let more_label = OptionData::with_system_default(
            id.for_setting(SettingId::MoreLabel),
            &catalog_defaults.more_label,
            Some(default_more_label())
        );

        let platform_integration = OptionData::with_system_default(
            id.for_setting(SettingId::PlatformIntegration),
            &catalog_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast = PodcastSettingsData::without_default_chains(
            &id,
            &catalog_defaults.podcast
        );

        let theme = ThemeSettingsData::without_default_chains(
            &id,
            &catalog_defaults.theme
        );

        CatalogDefaultsData {
            copy_link,
            discoverable,
            feeds,
            local_page,
            m3u,
            more_label,
            platform_integration,
            podcast,
            theme
        }
    }
}
