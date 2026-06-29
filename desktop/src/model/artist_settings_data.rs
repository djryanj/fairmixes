// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    ArtistDefaultChains,
    ArtistSettings,
    EnabledBool,
    Feeds,
    PlatformIntegration,
    YesBool
};

use crate::{
    ArtistSettingsData,
    ContextId,
    IdBuilder,
    OptionData,
    PodcastSettingsData,
    SettingId,
    ThemeSettingsData
};

use super::default_more_label;

impl ArtistSettingsData {
    pub fn from(
        artist_default_chains: &ArtistDefaultChains,
        artist_settings: &ArtistSettings,
        id: &IdBuilder
    ) -> ArtistSettingsData {
        let id = id.with_context(ContextId::ArtistSettings);

        let aliases = OptionData::with_system_default(
            id.for_setting(SettingId::Aliases),
            &artist_settings.aliases,
            None
        );

        let copy_link = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &artist_settings.copy_link,
            Some(EnabledBool::Enabled)
        );

        let discoverable = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.discoverable,
            id.for_setting(SettingId::Discoverable),
            &artist_settings.discoverable,
            Some(YesBool::Yes)
        );

        let external_page = OptionData::with_system_default(
            id.for_setting(SettingId::ExternalPage),
            &artist_settings.external_page,
            None
        );

        let false_aliases = OptionData::with_system_default(
            id.for_setting(SettingId::FalseAliases),
            &artist_settings.false_aliases,
            None
        );

        let feeds = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.feeds,
            id.for_setting(SettingId::Feeds),
            &artist_settings.feeds,
            Some(Feeds::default())
        );

        let homepage = OptionData::without_any_defaults(
            id.for_setting(SettingId::Homepage),
            &artist_settings.homepage
        );

        let image = OptionData::without_any_defaults(
            id.for_setting(SettingId::Image),
            &artist_settings.image
        );

        let image_description = OptionData::without_any_defaults(
            id.for_setting(SettingId::ImageDescription),
            &artist_settings.image_description
        );

        let links = OptionData::without_any_defaults(
            id.for_setting(SettingId::Links),
            &artist_settings.links
        );

        let local_page = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.local_page,
            id.for_setting(SettingId::LocalPage),
            &artist_settings.local_page,
            Some(YesBool::Yes)
        );

        let m3u = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &artist_settings.m3u,
            Some(EnabledBool::Disabled)
        );

        let more = OptionData::without_any_defaults(
            id.for_setting(SettingId::More),
            &artist_settings.more
        );

        let more_label = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &artist_settings.more_label,
            Some(default_more_label())
        );

        let name = OptionData::without_any_defaults(
            id.for_setting(SettingId::Name),
            &artist_settings.name
        );

        let offline = OptionData::without_any_defaults(
            id.for_setting(SettingId::Offline),
            &artist_settings.offline
        );

        // TODO: On the one hand permalinks do have a default
        // (generated) value, then again we would like to nudge
        // users to provide them (for link stability). Follow up ...
        let permalink = OptionData::without_any_defaults(
            id.for_setting(SettingId::Permalink),
            &artist_settings.permalink
        );

        let platform_integration = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &artist_settings.platform_integration,
            Some(PlatformIntegration::default())
        );

        let published = OptionData::without_any_defaults(
            id.for_setting(SettingId::Published),
            &artist_settings.published
        );

        let synopsis = OptionData::without_any_defaults(
            id.for_setting(SettingId::Synopsis),
            &artist_settings.synopsis
        );

        let podcast = PodcastSettingsData::from_options(
            &id,
            &artist_default_chains.podcast,
            &artist_settings.podcast
        );

        let theme = ThemeSettingsData::from_options(
            &id,
            &artist_default_chains.theme,
            &artist_settings.theme
        );

        let unlisted = OptionData::without_any_defaults(
            id.for_setting(SettingId::Unlisted),
            &artist_settings.unlisted
        );

        let updated = OptionData::without_any_defaults(
            id.for_setting(SettingId::Updated),
            &artist_settings.updated
        );

        ArtistSettingsData {
            aliases,
            copy_link,
            discoverable,
            external_page,
            false_aliases,
            feeds,
            homepage,
            image,
            image_description,
            links,
            local_page,
            m3u,
            more,
            more_label,
            name,
            offline,
            permalink,
            platform_integration,
            podcast,
            published,
            synopsis,
            theme,
            unlisted,
            updated
        }
    }
}
