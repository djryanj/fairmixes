// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::UniversalSettings;

use crate::{
    ContextId,
    IdBuilder,
    OptionData,
    PodcastSettingsData,
    SettingId,
    ThemeSettingsData,
    UniversalDefaultsData
};

impl UniversalDefaultsData {
    pub fn without_any_defaults(
        id: &IdBuilder,
        universal_settings: &UniversalSettings
    ) -> UniversalDefaultsData {
        let id = id.with_context(ContextId::UniversalSettings);

        let artists = OptionData::without_any_defaults(
            id.for_setting(SettingId::Artists),
            &universal_settings.artists
        );

        let copy_link = OptionData::without_any_defaults(
            id.for_setting(SettingId::CopyLink),
            &universal_settings.copy_link
        );

        let download_access = OptionData::without_any_defaults(
            id.for_setting(SettingId::DownloadAccess),
            &universal_settings.download_access
        );

        let download_codes = OptionData::without_any_defaults(
            id.for_setting(SettingId::DownloadCodes),
            &universal_settings.download_codes
        );

        let download_formats = OptionData::without_any_defaults(
            id.for_setting(SettingId::DownloadFormats),
            &universal_settings.download_formats
        );

        let download_links = OptionData::without_any_defaults(
            id.for_setting(SettingId::DownloadLinks),
            &universal_settings.download_links
        );

        let embedding = OptionData::without_any_defaults(
            id.for_setting(SettingId::Embedding),
            &universal_settings.embedding
        );

        let extra_downloads = OptionData::without_any_defaults(
            id.for_setting(SettingId::ExtraDownloads),
            &universal_settings.extra_downloads
        );

        let extras_label = OptionData::without_any_defaults(
            id.for_setting(SettingId::ExtrasLabel),
            &universal_settings.extras_label
        );

        let feeds = OptionData::without_any_defaults(
            id.for_setting(SettingId::Feeds),
            &universal_settings.feeds
        );

        let m3u = OptionData::without_any_defaults(
            id.for_setting(SettingId::M3u),
            &universal_settings.m3u
        );

        let more_label = OptionData::without_any_defaults(
            id.for_setting(SettingId::MoreLabel),
            &universal_settings.more_label
        );

        let payment_info = OptionData::without_any_defaults(
            id.for_setting(SettingId::PaymentInfo),
            &universal_settings.payment_info
        );

        let platform_integration = OptionData::without_any_defaults(
            id.for_setting(SettingId::PlatformIntegration),
            &universal_settings.platform_integration
        );

        let podcast = PodcastSettingsData::without_any_defaults(
            &id,
            &universal_settings.podcast
        );

        let price = OptionData::without_any_defaults(
            id.for_setting(SettingId::Price),
            &universal_settings.price
        );

        let theme = ThemeSettingsData::without_any_defaults(
            &id,
            &universal_settings.theme
        );

        let unlock_info = OptionData::without_any_defaults(
            id.for_setting(SettingId::UnlockInfo),
            &universal_settings.unlock_info
        );

        let visibility = OptionData::without_any_defaults(
            id.for_setting(SettingId::Visibility),
            &universal_settings.visibility
        );

        UniversalDefaultsData {
            artists,
            copy_link,
            download_access,
            download_codes,
            download_formats,
            download_links,
            embedding,
            extra_downloads,
            extras_label,
            feeds,
            m3u,
            more_label,
            payment_info,
            platform_integration,
            podcast,
            price,
            theme,
            unlock_info,
            visibility
        }
    }
}
