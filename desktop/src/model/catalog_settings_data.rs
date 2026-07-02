// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    CatalogDefaultChains,
    CatalogSettings,
    EnabledBool,
    Feeds,
    PlatformIntegration,
    Visibility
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
        catalog_settings: &CatalogSettings,
        id: &IdBuilder
    ) -> CatalogSettingsData {
        let id = id.with_context(ContextId::CatalogSettings);

        let copy_link = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &catalog_settings.copy_link,
            Some(EnabledBool::Enabled)
        );

        let external_page = OptionData::without_any_defaults(
            id.for_setting(SettingId::ExternalPage),
            &catalog_settings.external_page
        );

        let feeds = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.feeds,
            id.for_setting(SettingId::Feeds),
            &catalog_settings.feeds,
            Some(Feeds::default())
        );

        let homepage = OptionData::without_any_defaults(
            id.for_setting(SettingId::Homepage),
            &catalog_settings.homepage
        );

        let image = OptionData::without_any_defaults(
            id.for_setting(SettingId::Image),
            &catalog_settings.image
        );

        let image_description = OptionData::without_any_defaults(
            id.for_setting(SettingId::ImageDescription),
            &catalog_settings.image_description
        );

        let links = OptionData::without_any_defaults(
            id.for_setting(SettingId::Links),
            &catalog_settings.links
        );

        let m3u = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &catalog_settings.m3u,
            Some(EnabledBool::Disabled)
        );

        let more = OptionData::without_any_defaults(
            id.for_setting(SettingId::More),
            &catalog_settings.more
        );

        let more_label = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &catalog_settings.more_label,
            Some(default_more_label())
        );

        let permalink = OptionData::without_any_defaults(
            id.for_setting(SettingId::Permalink),
            &catalog_settings.permalink
        );

        let platform_integration = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &catalog_settings.platform_integration,
            Some(PlatformIntegration::default())
        );

        let published = OptionData::without_any_defaults(
            id.for_setting(SettingId::Published),
            &catalog_settings.published
        );

        let synopsis = OptionData::without_any_defaults(
            id.for_setting(SettingId::Synopsis),
            &catalog_settings.synopsis
        );

        let title = OptionData::without_any_defaults(
            id.for_setting(SettingId::Title),
            &catalog_settings.title
        );

        let podcast = PodcastSettingsData::from_options(
            &id,
            &catalog_default_chains.podcast,
            &catalog_settings.podcast
        );

        let theme = ThemeSettingsData::from_options(
            &id,
            &catalog_default_chains.theme,
            &catalog_settings.theme
        );

        let updated = OptionData::without_any_defaults(
            id.for_setting(SettingId::Updated),
            &catalog_settings.updated
        );

        let visibility = OptionData::with_default_chain_and_system_default(
            &catalog_default_chains.visibility,
            id.for_setting(SettingId::Visibility),
            &catalog_settings.visibility,
            Some(Visibility::default())
        );

        CatalogSettingsData {
            copy_link,
            external_page,
            feeds,
            image,
            image_description,
            homepage,
            links,
            m3u,
            more,
            more_label,
            permalink,
            platform_integration,
            podcast,
            published,
            synopsis,
            theme,
            title,
            updated,
            visibility
        }
    }
}
