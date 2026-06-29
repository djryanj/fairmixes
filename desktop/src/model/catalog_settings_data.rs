// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    CatalogDefaultChains,
    CatalogSettings,
    EnabledBool,
    Feeds,
    PlatformIntegration,
    YesBool
};

use crate::{
    CatalogSettingsData,
    ContextId,
    IdBuilder,
    OptionData,
    PodcastSettingsData,
    SettingId,
    ThemeSettingsData
};

use super::default_more_label;

impl CatalogSettingsData {
    pub fn from(
        catalog_default_chains: &CatalogDefaultChains,
        catalog_options: &CatalogSettings,
        id: &IdBuilder
    ) -> CatalogSettingsData {
        let id = id.with_context(ContextId::CatalogSettings);

        let copy_link = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &catalog_options.copy_link,
            Some(EnabledBool::Enabled)
        );

        let discoverable = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.discoverable,
            id.for_setting(SettingId::Discoverable),
            &catalog_options.discoverable,
            Some(YesBool::Yes)
        );

        let feeds = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.feeds,
            id.for_setting(SettingId::Feeds),
            &catalog_options.feeds,
            Some(Feeds::default())
        );

        let homepage = OptionData::without_any_defaults(
            id.for_setting(SettingId::Homepage),
            &catalog_options.homepage
        );

        let image = OptionData::without_any_defaults(
            id.for_setting(SettingId::Image),
            &catalog_options.image
        );

        let image_description = OptionData::without_any_defaults(
            id.for_setting(SettingId::ImageDescription),
            &catalog_options.image_description
        );

        let links = OptionData::without_any_defaults(
            id.for_setting(SettingId::Links),
            &catalog_options.links
        );

        let local_page = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.local_page,
            id.for_setting(SettingId::LocalPage),
            &catalog_options.local_page,
            Some(YesBool::Yes)
        );

        let m3u = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &catalog_options.m3u,
            Some(EnabledBool::Disabled)
        );

        let more = OptionData::without_any_defaults(
            id.for_setting(SettingId::More),
            &catalog_options.more
        );

        let more_label = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &catalog_options.more_label,
            Some(default_more_label())
        );

        let offline = OptionData::without_any_defaults(
            id.for_setting(SettingId::Offline),
            &catalog_options.offline
        );

        let permalink = OptionData::without_any_defaults(
            id.for_setting(SettingId::Permalink),
            &catalog_options.permalink
        );

        let platform_integration = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &catalog_options.platform_integration,
            Some(PlatformIntegration::default())
        );

        let published = OptionData::without_any_defaults(
            id.for_setting(SettingId::Published),
            &catalog_options.published
        );

        let synopsis = OptionData::without_any_defaults(
            id.for_setting(SettingId::Synopsis),
            &catalog_options.synopsis
        );

        let title = OptionData::without_any_defaults(
            id.for_setting(SettingId::Title),
            &catalog_options.title
        );

        let podcast = PodcastSettingsData::from_options(
            &id,
            &catalog_default_chains.podcast,
            &catalog_options.podcast
        );

        let theme = ThemeSettingsData::from_options(
            &id,
            &catalog_default_chains.theme,
            &catalog_options.theme
        );

        let unlisted = OptionData::without_any_defaults(
            id.for_setting(SettingId::Unlisted),
            &catalog_options.unlisted
        );

        let updated = OptionData::without_any_defaults(
            id.for_setting(SettingId::Updated),
            &catalog_options.updated
        );

        CatalogSettingsData {
            copy_link,
            discoverable,
            feeds,
            image,
            image_description,
            homepage,
            links,
            local_page,
            m3u,
            more,
            more_label,
            offline,
            permalink,
            platform_integration,
            podcast,
            published,
            synopsis,
            theme,
            title,
            unlisted,
            updated
        }
    }
}
