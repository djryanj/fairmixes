// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    ArtistDefaultChains,
    ArtistDefaults,
    EnabledBool,
    Feeds,
    PlatformIntegration,
    YesBool
};

use crate::{
    ArtistDefaultsData,
    ContextId,
    IdBuilder,
    OptionData,
    PodcastSettingsData,
    SettingId,
    ThemeSettingsData
};

use super::default_more_label;

impl ArtistDefaultsData {
    pub fn with_default_chains(
        artist_default_chains: &ArtistDefaultChains,
        artist_defaults: &ArtistDefaults,
        id: &IdBuilder
    ) -> ArtistDefaultsData {
        let id = id.with_context(ContextId::ArtistDefaults);

        let copy_link = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &artist_defaults.copy_link,
            Some(EnabledBool::Enabled)
        );

        let discoverable = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.discoverable,
            id.for_setting(SettingId::Discoverable),
            &artist_defaults.discoverable,
            Some(YesBool::Yes)
        );

        let feeds = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.feeds,
            id.for_setting(SettingId::Feeds),
            &artist_defaults.feeds,
            Some(Feeds::default())
        );

        let local_page = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.local_page,
            id.for_setting(SettingId::LocalPage),
            &artist_defaults.local_page,
            Some(YesBool::Yes)
        );

        let m3u = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &artist_defaults.m3u,
            Some(EnabledBool::Disabled)
        );

        let more_label = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &artist_defaults.more_label,
            Some(default_more_label())
        );

        let platform_integration = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &artist_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast = PodcastSettingsData::from_defaults(
            &id,
            &artist_default_chains.podcast,
            &artist_defaults.podcast
        );

        let theme = ThemeSettingsData::from_defaults(
            &id,
            &artist_default_chains.theme,
            &artist_defaults.theme
        );

        ArtistDefaultsData {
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
        artist_defaults: &ArtistDefaults,
        id: &IdBuilder
    ) -> ArtistDefaultsData {
        let id = id.with_context(ContextId::ArtistDefaults);

        let copy_link = OptionData::with_system_default(
            id.for_setting(SettingId::CopyLink),
            &artist_defaults.copy_link,
            Some(EnabledBool::Enabled)
        );

        let discoverable = OptionData::with_system_default(
            id.for_setting(SettingId::Discoverable),
            &artist_defaults.discoverable,
            Some(YesBool::Yes)
        );

        let feeds = OptionData::with_system_default(
            id.for_setting(SettingId::Feeds),
            &artist_defaults.feeds,
            Some(Feeds::default())
        );

        let local_page = OptionData::with_system_default(
            id.for_setting(SettingId::LocalPage),
            &artist_defaults.local_page,
            Some(YesBool::Yes)
        );

        let m3u = OptionData::with_system_default(
            id.for_setting(SettingId::M3u),
            &artist_defaults.m3u,
            Some(EnabledBool::Disabled)
        );

        let more_label = OptionData::with_system_default(
            id.for_setting(SettingId::MoreLabel),
            &artist_defaults.more_label,
            Some(default_more_label())
        );

        let platform_integration = OptionData::with_system_default(
            id.for_setting(SettingId::PlatformIntegration),
            &artist_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast = PodcastSettingsData::without_default_chains(
            &id,
            &artist_defaults.podcast
        );

        let theme = ThemeSettingsData::without_default_chains(
            &id,
            &artist_defaults.theme
        );

        ArtistDefaultsData {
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
