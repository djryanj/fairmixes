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
    YesBool
};

use crate::{
    ContextId,
    IdBuilder,
    MultitrackDefaultsData,
    OptionData,
    PodcastOptionsData,
    SettingId,
    ThemeOptionsData
};

impl MultitrackDefaultsData {
    pub fn with_default_chains(
        id: &IdBuilder,
        multitrack_default_chains: &MultitrackDefaultChains,
        multitrack_defaults: &MultitrackDefaults
    ) -> MultitrackDefaultsData {
        let id = id.with_context(ContextId::MultitrackDefaults);

        let copy_link = OptionData::with_default_chain(
            &multitrack_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &multitrack_defaults.copy_link,
            Some(EnabledBool::Enabled)
        );

        let download_access = OptionData::with_default_chain(
            &multitrack_default_chains.download_access,
            id.for_setting(SettingId::DownloadAccess),
            &multitrack_defaults.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = OptionData::with_default_chain(
            &multitrack_default_chains.download_codes,
            id.for_setting(SettingId::DownloadCodes),
            &multitrack_defaults.download_codes,
            None
        );

        let download_formats = OptionData::with_default_chain(
            &multitrack_default_chains.download_formats,
            id.for_setting(SettingId::DownloadFormats),
            &multitrack_defaults.download_formats,
            Some(DownloadFormats::None)
        );

        let download_links = OptionData::with_default_chain(
            &multitrack_default_chains.download_links,
            id.for_setting(SettingId::DownloadLinks),
            &multitrack_defaults.download_links,
            None
        );

        let embedding = OptionData::with_default_chain(
            &multitrack_default_chains.embedding,
            id.for_setting(SettingId::Embedding),
            &multitrack_defaults.embedding,
            Some(EnabledBool::Disabled)
        );

        let extra_downloads = OptionData::with_default_chain(
            &multitrack_default_chains.extra_downloads,
            id.for_setting(SettingId::ExtraDownloads),
            &multitrack_defaults.extra_downloads,
            Some(ExtraDownloads::default())
        );

        let extras_label = OptionData::with_default_chain(
            &multitrack_default_chains.extras_label,
            id.for_setting(SettingId::ExtrasLabel),
            &multitrack_defaults.extras_label,
            None
        );

        let feeds = OptionData::with_default_chain(
            &multitrack_default_chains.feeds,
            id.for_setting(SettingId::Feeds),
            &multitrack_defaults.feeds,
            Some(Feeds::default())
        );

        let local_page = OptionData::with_default_chain(
            &multitrack_default_chains.local_page,
            id.for_setting(SettingId::LocalPage),
            &multitrack_defaults.local_page,
            Some(YesBool::Yes)
        );

        let m3u = OptionData::with_default_chain(
            &multitrack_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &multitrack_defaults.m3u,
            Some(EnabledBool::Disabled)
        );

        let more_label = OptionData::with_default_chain(
            &multitrack_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &multitrack_defaults.more_label,
            None
        );

        let payment_info = OptionData::with_default_chain(
            &multitrack_default_chains.payment_info,
            id.for_setting(SettingId::PaymentInfo),
            &multitrack_defaults.payment_info,
            None
        );

        let platform_integration = OptionData::with_default_chain(
            &multitrack_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &multitrack_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast = PodcastOptionsData::from_defaults(
            &id,
            &multitrack_default_chains.podcast,
            &multitrack_defaults.podcast
        );

        let presentation = OptionData::with_default_chain(
            &multitrack_default_chains.presentation,
            id.for_setting(SettingId::Presentation),
            &multitrack_defaults.presentation,
            Some(Presentation::default())
        );

        let price = OptionData::with_default_chain(
            &multitrack_default_chains.price,
            id.for_setting(SettingId::Price),
            &multitrack_defaults.price,
            Some(Price::default())
        );

        let searchable = OptionData::with_default_chain(
            &multitrack_default_chains.searchable,
            id.for_setting(SettingId::Searchable),
            &multitrack_defaults.searchable,
            Some(YesBool::Yes)
        );

        let theme = ThemeOptionsData::from_defaults(
            &id,
            &multitrack_default_chains.theme,
            &multitrack_defaults.theme
        );

        let unlock_info = OptionData::with_default_chain(
            &multitrack_default_chains.unlock_info,
            id.for_setting(SettingId::UnlockInfo),
            &multitrack_defaults.unlock_info,
            None
        );

        MultitrackDefaultsData {
            copy_link,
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
            payment_info,
            platform_integration,
            podcast,
            presentation,
            price,
            searchable,
            theme,
            unlock_info
        }
    }

    pub fn without_default_chains(
        id: &IdBuilder,
        multitrack_defaults: &MultitrackDefaults
    ) -> MultitrackDefaultsData {
        let id = id.with_context(ContextId::MultitrackDefaults);

        let copy_link = OptionData::without_default_chain2(
            id.for_setting(SettingId::CopyLink),
            &multitrack_defaults.copy_link,
            Some(EnabledBool::Enabled)
        );

        let download_access = OptionData::without_default_chain2(
            id.for_setting(SettingId::DownloadAccess),
            &multitrack_defaults.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = OptionData::without_default_chain2(
            id.for_setting(SettingId::DownloadCodes),
            &multitrack_defaults.download_codes,
            None
        );

        let download_formats = OptionData::without_default_chain2(
            id.for_setting(SettingId::DownloadFormats),
            &multitrack_defaults.download_formats,
            None
        );

        let download_links = OptionData::without_default_chain2(
            id.for_setting(SettingId::DownloadLinks),
            &multitrack_defaults.download_links,
            None
        );

        let embedding = OptionData::without_default_chain2(
            id.for_setting(SettingId::Embedding),
            &multitrack_defaults.embedding,
            Some(EnabledBool::Disabled)
        );

        let extra_downloads = OptionData::without_default_chain2(
            id.for_setting(SettingId::ExtraDownloads),
            &multitrack_defaults.extra_downloads,
            Some(ExtraDownloads::default())
        );

        let extras_label = OptionData::without_default_chain2(
            id.for_setting(SettingId::ExtrasLabel),
            &multitrack_defaults.extras_label,
            None
        );

        let feeds = OptionData::without_default_chain2(
            id.for_setting(SettingId::Feeds),
            &multitrack_defaults.feeds,
            Some(Feeds::default())
        );

        let local_page = OptionData::without_default_chain2(
            id.for_setting(SettingId::LocalPage),
            &multitrack_defaults.local_page,
            Some(YesBool::Yes)
        );

        let m3u = OptionData::without_default_chain2(
            id.for_setting(SettingId::M3u),
            &multitrack_defaults.m3u,
            Some(EnabledBool::Disabled)
        );

        let more_label = OptionData::without_default_chain2(
            id.for_setting(SettingId::MoreLabel),
            &multitrack_defaults.more_label,
            None
        );

        let payment_info = OptionData::without_default_chain2(
            id.for_setting(SettingId::PaymentInfo),
            &multitrack_defaults.payment_info,
            None
        );

        let platform_integration = OptionData::without_default_chain2(
            id.for_setting(SettingId::PlatformIntegration),
            &multitrack_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let presentation = OptionData::without_default_chain2(
            id.for_setting(SettingId::Presentation),
            &multitrack_defaults.presentation,
            Some(Presentation::default())
        );

        let price = OptionData::without_default_chain2(
            id.for_setting(SettingId::Price),
            &multitrack_defaults.price,
            Some(Price::default())
        );

        let podcast = PodcastOptionsData::without_default_chains(
            &id,
            &multitrack_defaults.podcast
        );

        let searchable = OptionData::without_default_chain2(
            id.for_setting(SettingId::Searchable),
            &multitrack_defaults.searchable,
            Some(YesBool::Yes)
        );

        let theme = ThemeOptionsData::without_default_chains(
            &id,
            &multitrack_defaults.theme
        );

        let unlock_info = OptionData::without_default_chain2(
            id.for_setting(SettingId::UnlockInfo),
            &multitrack_defaults.unlock_info,
            None
        );

        MultitrackDefaultsData {
            copy_link,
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
            payment_info,
            platform_integration,
            podcast,
            presentation,
            price,
            searchable,
            theme,
            unlock_info
        }
    }
}
