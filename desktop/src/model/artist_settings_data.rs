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
        artist_options: &ArtistSettings,
        id: &IdBuilder
    ) -> ArtistSettingsData {
        let id = id.with_context(ContextId::ArtistSettings);

        let aliases = OptionData::with_system_default(
            id.for_setting(SettingId::Aliases),
            &artist_options.aliases,
            None
        );

        let copy_link = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &artist_options.copy_link,
            Some(EnabledBool::Enabled)
        );

        let discoverable = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.discoverable,
            id.for_setting(SettingId::Discoverable),
            &artist_options.discoverable,
            Some(YesBool::Yes)
        );

        let external_page = OptionData::with_system_default(
            id.for_setting(SettingId::ExternalPage),
            &artist_options.external_page,
            None
        );

        let false_aliases = OptionData::with_system_default(
            id.for_setting(SettingId::FalseAliases),
            &artist_options.false_aliases,
            None
        );

        let feeds = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.feeds,
            id.for_setting(SettingId::Feeds),
            &artist_options.feeds,
            Some(Feeds::default())
        );

        let homepage = OptionData::without_any_defaults(
            id.for_setting(SettingId::Homepage),
            &artist_options.homepage
        );

        let image = OptionData::without_any_defaults(
            id.for_setting(SettingId::Image),
            &artist_options.image
        );

        let image_description = OptionData::without_any_defaults(
            id.for_setting(SettingId::ImageDescription),
            &artist_options.image_description
        );

        let links = OptionData::without_any_defaults(
            id.for_setting(SettingId::Links),
            &artist_options.links
        );

        let local_page = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.local_page,
            id.for_setting(SettingId::LocalPage),
            &artist_options.local_page,
            Some(YesBool::Yes)
        );

        let m3u = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &artist_options.m3u,
            Some(EnabledBool::Disabled)
        );

        let more = OptionData::without_any_defaults(
            id.for_setting(SettingId::More),
            &artist_options.more
        );

        let more_label = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &artist_options.more_label,
            Some(default_more_label())
        );

        let name = OptionData::without_any_defaults(
            id.for_setting(SettingId::Name),
            &artist_options.name
        );

        let offline = OptionData::without_any_defaults(
            id.for_setting(SettingId::Offline),
            &artist_options.offline
        );

        // TODO: On the one hand permalinks do have a default
        // (generated) value, then again we would like to nudge
        // users to provide them (for link stability). Follow up ...
        let permalink = OptionData::without_any_defaults(
            id.for_setting(SettingId::Permalink),
            &artist_options.permalink
        );

        let platform_integration = OptionData::with_default_chain_and_system_default(
            &artist_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &artist_options.platform_integration,
            Some(PlatformIntegration::default())
        );

        let published = OptionData::without_any_defaults(
            id.for_setting(SettingId::Published),
            &artist_options.published
        );

        let synopsis = OptionData::without_any_defaults(
            id.for_setting(SettingId::Synopsis),
            &artist_options.synopsis
        );

        let podcast = PodcastSettingsData::from_options(
            &id,
            &artist_default_chains.podcast,
            &artist_options.podcast
        );

        let theme = ThemeSettingsData::from_options(
            &id,
            &artist_default_chains.theme,
            &artist_options.theme
        );

        let unlisted = OptionData::without_any_defaults(
            id.for_setting(SettingId::Unlisted),
            &artist_options.unlisted
        );

        let updated = OptionData::without_any_defaults(
            id.for_setting(SettingId::Updated),
            &artist_options.updated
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
