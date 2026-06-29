// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    DownloadAccess,
    DownloadFormats,
    EnabledBool,
    ExtraDownloads,
    PlatformIntegration,
    Price,
    StreamingQuality,
    TrackDefaultChains,
    TrackDefaults,
    TrackNumbering,
    YesBool
};

use crate::{
    ContextId,
    IdBuilder,
    OptionData,
    SettingId,
    TagSettingsData,
    ThemeSettingsData,
    TrackDefaultsData
};

use super::{default_extras_label, default_more_label};

impl TrackDefaultsData {
    pub fn with_default_chains(
        id: &IdBuilder,
        track_default_chains: &TrackDefaultChains,
        track_defaults: &TrackDefaults
    ) -> TrackDefaultsData {
        let id = id.with_context(ContextId::TrackDefaults);

        let artists = OptionData::with_default_chain_and_system_default(
            &track_default_chains.artists,
            id.for_setting(SettingId::Artists),
            &track_defaults.artists,
            None
        );

        let copy_link = OptionData::with_default_chain_and_system_default(
            &track_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &track_defaults.copy_link,
            Some(EnabledBool::Enabled)
        );

        let discoverable = OptionData::with_default_chain_and_system_default(
            &track_default_chains.discoverable,
            id.for_setting(SettingId::Discoverable),
            &track_defaults.discoverable,
            Some(YesBool::Yes)
        );

        let download_access = OptionData::with_default_chain_and_system_default(
            &track_default_chains.download_access,
            id.for_setting(SettingId::DownloadAccess),
            &track_defaults.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = OptionData::with_default_chain_and_system_default(
            &track_default_chains.download_codes,
            id.for_setting(SettingId::DownloadCodes),
            &track_defaults.download_codes,
            None
        );

        let download_formats = OptionData::with_default_chain_and_system_default(
            &track_default_chains.download_formats,
            id.for_setting(SettingId::DownloadFormats),
            &track_defaults.download_formats,
            Some(DownloadFormats::None)
        );

        let download_links = OptionData::with_default_chain_and_system_default(
            &track_default_chains.download_links,
            id.for_setting(SettingId::DownloadLinks),
            &track_defaults.download_links,
            None
        );

        let embedding = OptionData::with_default_chain_and_system_default(
            &track_default_chains.embedding,
            id.for_setting(SettingId::Embedding),
            &track_defaults.embedding,
            Some(EnabledBool::Disabled)
        );

        let extra_downloads = OptionData::with_default_chain_and_system_default(
            &track_default_chains.extra_downloads,
            id.for_setting(SettingId::ExtraDownloads),
            &track_defaults.extra_downloads,
            Some(ExtraDownloads::default())
        );

        let extras_label = OptionData::with_default_chain_and_system_default(
            &track_default_chains.extras_label,
            id.for_setting(SettingId::ExtrasLabel),
            &track_defaults.extras_label,
            Some(default_extras_label())
        );

        let local_page = OptionData::with_default_chain_and_system_default(
            &track_default_chains.local_page,
            id.for_setting(SettingId::LocalPage),
            &track_defaults.local_page,
            Some(YesBool::Yes)
        );

        let more_label = OptionData::with_default_chain_and_system_default(
            &track_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &track_defaults.more_label,
            Some(default_more_label())
        );

        let numbering = OptionData::with_default_chain_and_system_default(
            &track_default_chains.numbering,
            id.for_setting(SettingId::Numbering),
            &track_defaults.numbering,
            Some(TrackNumbering::default())
        );

        let payment_info = OptionData::with_default_chain_and_system_default(
            &track_default_chains.payment_info,
            id.for_setting(SettingId::PaymentInfo),
            &track_defaults.payment_info,
            None
        );

        let platform_integration = OptionData::with_default_chain_and_system_default(
            &track_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &track_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast_explicit = OptionData::with_default_chain_and_system_default(
            &track_default_chains.podcast_explicit,
            id.for_setting(SettingId::PodcastExplicit),
            &track_defaults.podcast_explicit,
            Some(YesBool::No)
        );

        let price = OptionData::with_default_chain_and_system_default(
            &track_default_chains.price,
            id.for_setting(SettingId::Price),
            &track_defaults.price,
            Some(Price::default())
        );

        let speed_controls = OptionData::with_default_chain_and_system_default(
            &track_default_chains.speed_controls,
            id.for_setting(SettingId::SpeedControls),
            &track_defaults.speed_controls,
            Some(EnabledBool::Disabled)
        );

        let streamable = OptionData::with_default_chain_and_system_default(
            &track_default_chains.streamable,
            id.for_setting(SettingId::Streamable),
            &track_defaults.streamable,
            Some(YesBool::Yes)
        );

        let streaming_quality = OptionData::with_default_chain_and_system_default(
            &track_default_chains.streaming_quality,
            id.for_setting(SettingId::StreamingQuality),
            &track_defaults.streaming_quality,
            Some(StreamingQuality::default())
        );

        let tags = TagSettingsData::from_defaults(
            &id,
            &track_default_chains.tags,
            &track_defaults.tags
        );

        let theme = ThemeSettingsData::from_defaults(
            &id,
            &track_default_chains.theme,
            &track_defaults.theme
        );

        let unlock_info = OptionData::with_default_chain_and_system_default(
            &track_default_chains.unlock_info,
            id.for_setting(SettingId::UnlockInfo),
            &track_defaults.unlock_info,
            None
        );

        TrackDefaultsData {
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
            local_page,
            more_label,
            numbering,
            payment_info,
            platform_integration,
            podcast_explicit,
            price,
            speed_controls,
            streamable,
            streaming_quality,
            tags,
            theme,
            unlock_info
        }
    }

    pub fn without_default_chains(
        id: &IdBuilder,
        track_defaults: &TrackDefaults
    ) -> TrackDefaultsData {
        let id = id.with_context(ContextId::TrackDefaults);

        let artists = OptionData::with_system_default(
            id.for_setting(SettingId::Artists),
            &track_defaults.artists,
            None
        );

        let copy_link = OptionData::with_system_default(
            id.for_setting(SettingId::CopyLink),
            &track_defaults.copy_link,
            Some(EnabledBool::Enabled)
        );

        let discoverable = OptionData::with_system_default(
            id.for_setting(SettingId::Discoverable),
            &track_defaults.discoverable,
            Some(YesBool::Yes)
        );

        let download_access = OptionData::with_system_default(
            id.for_setting(SettingId::DownloadAccess),
            &track_defaults.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = OptionData::with_system_default(
            id.for_setting(SettingId::DownloadCodes),
            &track_defaults.download_codes,
            None
        );

        let download_formats = OptionData::with_system_default(
            id.for_setting(SettingId::DownloadFormats),
            &track_defaults.download_formats,
            None
        );

        let download_links = OptionData::with_system_default(
            id.for_setting(SettingId::DownloadLinks),
            &track_defaults.download_links,
            None
        );

        let embedding = OptionData::with_system_default(
            id.for_setting(SettingId::Embedding),
            &track_defaults.embedding,
            Some(EnabledBool::Disabled)
        );

        let extra_downloads = OptionData::with_system_default(
            id.for_setting(SettingId::ExtraDownloads),
            &track_defaults.extra_downloads,
            Some(ExtraDownloads::default())
        );

        let extras_label = OptionData::with_system_default(
            id.for_setting(SettingId::ExtrasLabel),
            &track_defaults.extras_label,
            Some(default_extras_label())
        );

        let local_page = OptionData::with_system_default(
            id.for_setting(SettingId::LocalPage),
            &track_defaults.local_page,
            Some(YesBool::Yes)
        );

        let more_label = OptionData::with_system_default(
            id.for_setting(SettingId::MoreLabel),
            &track_defaults.more_label,
            Some(default_more_label())
        );

        let numbering = OptionData::with_system_default(
            id.for_setting(SettingId::Numbering),
            &track_defaults.numbering,
            Some(TrackNumbering::default())
        );

        let payment_info = OptionData::with_system_default(
            id.for_setting(SettingId::PaymentInfo),
            &track_defaults.payment_info,
            None
        );

        let platform_integration = OptionData::with_system_default(
            id.for_setting(SettingId::PlatformIntegration),
            &track_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast_explicit = OptionData::with_system_default(
            id.for_setting(SettingId::PodcastExplicit),
            &track_defaults.podcast_explicit,
            Some(YesBool::No)
        );

        let price = OptionData::with_system_default(
            id.for_setting(SettingId::Price),
            &track_defaults.price,
            Some(Price::default())
        );

        let speed_controls = OptionData::with_system_default(
            id.for_setting(SettingId::SpeedControls),
            &track_defaults.speed_controls,
            Some(EnabledBool::Disabled)
        );

        let streamable = OptionData::with_system_default(
            id.for_setting(SettingId::Streamable),
            &track_defaults.streamable,
            Some(YesBool::Yes)
        );

        let streaming_quality = OptionData::with_system_default(
            id.for_setting(SettingId::StreamingQuality),
            &track_defaults.streaming_quality,
            Some(StreamingQuality::default())
        );

        let tags = TagSettingsData::without_default_chains(
            &id,
            &track_defaults.tags
        );

        let theme = ThemeSettingsData::without_default_chains(
            &id,
            &track_defaults.theme
        );

        let unlock_info = OptionData::with_system_default(
            id.for_setting(SettingId::UnlockInfo),
            &track_defaults.unlock_info,
            None
        );

        TrackDefaultsData {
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
            local_page,
            more_label,
            numbering,
            payment_info,
            platform_integration,
            podcast_explicit,
            price,
            speed_controls,
            streamable,
            streaming_quality,
            tags,
            theme,
            unlock_info
        }
    }
}
