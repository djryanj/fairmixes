// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    ArtistDefaultChains,
    ArtistDefaults,
    PlatformIntegration
};

use crate::{
    ArtistDefaultsData,
    ContextId,
    IdBuilder,
    OptionData,
    PodcastOptionsData,
    SettingId,
    ThemeOptionsData
};

impl ArtistDefaultsData {
    pub fn with_default_chains(
        artist_default_chains: &ArtistDefaultChains,
        artist_defaults: &ArtistDefaults,
        id: &IdBuilder
    ) -> ArtistDefaultsData {
        let id = id.with_context(ContextId::ArtistDefaults);

        let copy_link = OptionData::with_default_chain2(
            &artist_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &artist_defaults.copy_link,
            Some(true)
        );

        let m3u = OptionData::with_default_chain2(
            &artist_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &artist_defaults.m3u,
            Some(false)
        );

        let more_label = OptionData::with_default_chain2(
            &artist_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &artist_defaults.more_label,
            None
        );

        let platform_integration = OptionData::with_default_chain2(
            &artist_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &artist_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast = PodcastOptionsData::from_defaults(
            &id,
            &artist_default_chains.podcast,
            &artist_defaults.podcast
        );

        let theme = ThemeOptionsData::from_defaults(
            &id,
            &artist_default_chains.theme,
            &artist_defaults.theme
        );

        ArtistDefaultsData {
            copy_link,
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

        let copy_link = OptionData::without_default_chain2(
            id.for_setting(SettingId::CopyLink),
            &artist_defaults.copy_link,
            Some(true)
        );

        let m3u = OptionData::without_default_chain2(
            id.for_setting(SettingId::M3u),
            &artist_defaults.m3u,
            Some(false)
        );

        let more_label = OptionData::without_default_chain2(
            id.for_setting(SettingId::MoreLabel),
            &artist_defaults.more_label,
            None
        );

        let platform_integration = OptionData::without_default_chain2(
            id.for_setting(SettingId::PlatformIntegration),
            &artist_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast = PodcastOptionsData::without_default_chains(
            &id,
            &artist_defaults.podcast
        );

        let theme = ThemeOptionsData::without_default_chains(
            &id,
            &artist_defaults.theme
        );

        ArtistDefaultsData {
            copy_link,
            m3u,
            more_label,
            platform_integration,
            podcast,
            theme
        }
    }
}
