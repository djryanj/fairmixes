// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    DownloadAccess,
    DownloadFormats,
    EnabledBool,
    ExtraDownloads,
    Feeds,
    MultitrackDefaultChains,
    MultitrackDefaults,
    PlatformIntegration,
    Presentation,
    Price,
    TrackOrder,
    YesBool
};

use crate::{
    ContextId,
    IdBuilder,
    MultitrackDefaultsData,
    OptionData,
    PodcastSettingsData,
    SettingId,
    ThemeSettingsData
};

use super::{default_extras_label, default_more_label};

impl MultitrackDefaultsData {
    pub fn with_default_chains(
        id: &IdBuilder,
        multitrack_default_chains: &MultitrackDefaultChains,
        multitrack_defaults: &MultitrackDefaults
    ) -> MultitrackDefaultsData {
        let id = id.with_context(ContextId::MultitrackDefaults);

        let artists = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.artists,
            id.for_setting(SettingId::Artists),
            &multitrack_defaults.artists,
            None
        );

        let copy_link = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &multitrack_defaults.copy_link,
            Some(EnabledBool::Enabled)
        );

        let discoverable = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.discoverable,
            id.for_setting(SettingId::Discoverable),
            &multitrack_defaults.discoverable,
            Some(YesBool::Yes)
        );

        let download_access = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.download_access,
            id.for_setting(SettingId::DownloadAccess),
            &multitrack_defaults.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.download_codes,
            id.for_setting(SettingId::DownloadCodes),
            &multitrack_defaults.download_codes,
            None
        );

        let download_formats = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.download_formats,
            id.for_setting(SettingId::DownloadFormats),
            &multitrack_defaults.download_formats,
            Some(DownloadFormats::None)
        );

        let download_links = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.download_links,
            id.for_setting(SettingId::DownloadLinks),
            &multitrack_defaults.download_links,
            None
        );

        let embedding = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.embedding,
            id.for_setting(SettingId::Embedding),
            &multitrack_defaults.embedding,
            Some(EnabledBool::Disabled)
        );

        let extra_downloads = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.extra_downloads,
            id.for_setting(SettingId::ExtraDownloads),
            &multitrack_defaults.extra_downloads,
            Some(ExtraDownloads::default())
        );

        let extras_label = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.extras_label,
            id.for_setting(SettingId::ExtrasLabel),
            &multitrack_defaults.extras_label,
            Some(default_extras_label())
        );

        let feeds = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.feeds,
            id.for_setting(SettingId::Feeds),
            &multitrack_defaults.feeds,
            Some(Feeds::default())
        );

        let local_page = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.local_page,
            id.for_setting(SettingId::LocalPage),
            &multitrack_defaults.local_page,
            Some(YesBool::Yes)
        );

        let m3u = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &multitrack_defaults.m3u,
            Some(EnabledBool::Disabled)
        );

        let more_label = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &multitrack_defaults.more_label,
            Some(default_more_label())
        );

        let order = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.order,
            id.for_setting(SettingId::Order),
            &multitrack_defaults.order,
            Some(TrackOrder::default())
        );

        let payment_info = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.payment_info,
            id.for_setting(SettingId::PaymentInfo),
            &multitrack_defaults.payment_info,
            None
        );

        let platform_integration = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &multitrack_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast = PodcastSettingsData::from_defaults(
            &id,
            &multitrack_default_chains.podcast,
            &multitrack_defaults.podcast
        );

        let presentation = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.presentation,
            id.for_setting(SettingId::Presentation),
            &multitrack_defaults.presentation,
            Some(Presentation::default())
        );

        let price = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.price,
            id.for_setting(SettingId::Price),
            &multitrack_defaults.price,
            Some(Price::default())
        );

        let theme = ThemeSettingsData::from_defaults(
            &id,
            &multitrack_default_chains.theme,
            &multitrack_defaults.theme
        );

        let unlock_info = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.unlock_info,
            id.for_setting(SettingId::UnlockInfo),
            &multitrack_defaults.unlock_info,
            None
        );

        MultitrackDefaultsData {
            artists,
            copy_link,
            discoverable,
            download_access,
            download_codes,
            download_formats,
            download_links,
            embedding,
            extra_downloads,
            extras_label,
            feeds,
            local_page,
            m3u,
            more_label,
            order,
            payment_info,
            platform_integration,
            podcast,
            presentation,
            price,
            theme,
            unlock_info
        }
    }

    pub fn without_default_chains(
        id: &IdBuilder,
        multitrack_defaults: &MultitrackDefaults
    ) -> MultitrackDefaultsData {
        let id = id.with_context(ContextId::MultitrackDefaults);

        let artists = OptionData::with_system_default(
            id.for_setting(SettingId::Artists),
            &multitrack_defaults.artists,
            None
        );

        let copy_link = OptionData::with_system_default(
            id.for_setting(SettingId::CopyLink),
            &multitrack_defaults.copy_link,
            Some(EnabledBool::Enabled)
        );

        let discoverable = OptionData::with_system_default(
            id.for_setting(SettingId::Discoverable),
            &multitrack_defaults.discoverable,
            Some(YesBool::Yes)
        );

        let download_access = OptionData::with_system_default(
            id.for_setting(SettingId::DownloadAccess),
            &multitrack_defaults.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = OptionData::with_system_default(
            id.for_setting(SettingId::DownloadCodes),
            &multitrack_defaults.download_codes,
            None
        );

        let download_formats = OptionData::with_system_default(
            id.for_setting(SettingId::DownloadFormats),
            &multitrack_defaults.download_formats,
            None
        );

        let download_links = OptionData::with_system_default(
            id.for_setting(SettingId::DownloadLinks),
            &multitrack_defaults.download_links,
            None
        );

        let embedding = OptionData::with_system_default(
            id.for_setting(SettingId::Embedding),
            &multitrack_defaults.embedding,
            Some(EnabledBool::Disabled)
        );

        let extra_downloads = OptionData::with_system_default(
            id.for_setting(SettingId::ExtraDownloads),
            &multitrack_defaults.extra_downloads,
            Some(ExtraDownloads::default())
        );

        let extras_label = OptionData::with_system_default(
            id.for_setting(SettingId::ExtrasLabel),
            &multitrack_defaults.extras_label,
            Some(default_extras_label())
        );

        let feeds = OptionData::with_system_default(
            id.for_setting(SettingId::Feeds),
            &multitrack_defaults.feeds,
            Some(Feeds::default())
        );

        let local_page = OptionData::with_system_default(
            id.for_setting(SettingId::LocalPage),
            &multitrack_defaults.local_page,
            Some(YesBool::Yes)
        );

        let m3u = OptionData::with_system_default(
            id.for_setting(SettingId::M3u),
            &multitrack_defaults.m3u,
            Some(EnabledBool::Disabled)
        );

        let more_label = OptionData::with_system_default(
            id.for_setting(SettingId::MoreLabel),
            &multitrack_defaults.more_label,
            Some(default_more_label())
        );

        let order = OptionData::with_system_default(
            id.for_setting(SettingId::Order),
            &multitrack_defaults.order,
            Some(TrackOrder::default())
        );

        let payment_info = OptionData::with_system_default(
            id.for_setting(SettingId::PaymentInfo),
            &multitrack_defaults.payment_info,
            None
        );

        let platform_integration = OptionData::with_system_default(
            id.for_setting(SettingId::PlatformIntegration),
            &multitrack_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let presentation = OptionData::with_system_default(
            id.for_setting(SettingId::Presentation),
            &multitrack_defaults.presentation,
            Some(Presentation::default())
        );

        let price = OptionData::with_system_default(
            id.for_setting(SettingId::Price),
            &multitrack_defaults.price,
            Some(Price::default())
        );

        let podcast = PodcastSettingsData::without_default_chains(
            &id,
            &multitrack_defaults.podcast
        );

        let theme = ThemeSettingsData::without_default_chains(
            &id,
            &multitrack_defaults.theme
        );

        let unlock_info = OptionData::with_system_default(
            id.for_setting(SettingId::UnlockInfo),
            &multitrack_defaults.unlock_info,
            None
        );

        MultitrackDefaultsData {
            artists,
            copy_link,
            discoverable,
            download_access,
            download_codes,
            download_formats,
            download_links,
            embedding,
            extra_downloads,
            extras_label,
            feeds,
            local_page,
            m3u,
            more_label,
            order,
            payment_info,
            platform_integration,
            podcast,
            presentation,
            price,
            theme,
            unlock_info
        }
    }
}
