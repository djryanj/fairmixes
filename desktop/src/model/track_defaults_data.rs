// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    DownloadAccess,
    PlatformIntegration,
    Price,
    StreamingQuality,
    TagAgenda,
    TrackDefaultChains,
    TrackDefaults,
    TrackNumbering
};

use crate::{
    ContextId,
    IdBuilder,
    OptionData,
    SettingId,
    SettingVecStringData,
    ThemeOptionsData,
    TrackDefaultsData
};

impl TrackDefaultsData {
    pub fn with_default_chains(
        id: &IdBuilder,
        track_default_chains: &TrackDefaultChains,
        track_defaults: &TrackDefaults
    ) -> TrackDefaultsData {
        let id = id.with_context(ContextId::TrackDefaults);

        let copy_link = OptionData::with_default_chain(
            &track_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &track_defaults.copy_link,
            Some(true)
        );

        let download_access = OptionData::with_default_chain(
            &track_default_chains.download_access,
            id.for_setting(SettingId::DownloadAccess),
            &track_defaults.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = SettingVecStringData::with_default_chain2(
            &track_default_chains.download_codes,
            id.for_setting(SettingId::DownloadCodes),
            &track_defaults.download_codes,
            None
        );

        let download_formats = OptionData::with_default_chain(
            &track_default_chains.download_formats,
            id.for_setting(SettingId::DownloadFormats),
            &track_defaults.download_formats,
            None
        );

        let more_label = OptionData::with_default_chain(
            &track_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &track_defaults.more_label,
            None
        );

        let numbering = OptionData::with_default_chain(
            &track_default_chains.numbering,
            id.for_setting(SettingId::Numbering),
            &track_defaults.numbering,
            Some(TrackNumbering::default())
        );

        let platform_integration = OptionData::with_default_chain(
            &track_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &track_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast_explicit = OptionData::with_default_chain(
            &track_default_chains.podcast_explicit,
            id.for_setting(SettingId::PodcastExplicit),
            &track_defaults.podcast_explicit,
            Some(false)
        );

        let price = OptionData::with_default_chain(
            &track_default_chains.price,
            id.for_setting(SettingId::Price),
            &track_defaults.price,
            Some(Price::default())
        );

        let streaming_quality = OptionData::with_default_chain(
            &track_default_chains.streaming_quality,
            id.for_setting(SettingId::StreamingQuality),
            &track_defaults.streaming_quality,
            Some(StreamingQuality::default())
        );

        let tags = OptionData::with_default_chain(
            &track_default_chains.tags,
            id.for_setting(SettingId::Tags),
            &track_defaults.tags,
            Some(TagAgenda::default())
        );

        let theme = ThemeOptionsData::from_defaults(
            &id,
            &track_default_chains.theme,
            &track_defaults.theme
        );

        TrackDefaultsData {
            copy_link,
            download_access,
            download_codes,
            download_formats,
            more_label,
            numbering,
            platform_integration,
            podcast_explicit,
            price,
            streaming_quality,
            tags,
            theme
        }
    }

    pub fn without_default_chains(
        id: &IdBuilder,
        track_defaults: &TrackDefaults
    ) -> TrackDefaultsData {
        let id = id.with_context(ContextId::TrackDefaults);

        let copy_link = OptionData::without_default_chain2(
            id.for_setting(SettingId::CopyLink),
            &track_defaults.copy_link,
            Some(true)
        );

        let download_access = OptionData::without_default_chain2(
            id.for_setting(SettingId::DownloadAccess),
            &track_defaults.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = SettingVecStringData::without_default_chain2(
            id.for_setting(SettingId::DownloadCodes),
            &track_defaults.download_codes,
            None
        );

        let download_formats = OptionData::without_default_chain2(
            id.for_setting(SettingId::DownloadFormats),
            &track_defaults.download_formats,
            None
        );

        let more_label = OptionData::without_default_chain2(
            id.for_setting(SettingId::MoreLabel),
            &track_defaults.more_label,
            None
        );

        let numbering = OptionData::without_default_chain2(
            id.for_setting(SettingId::Numbering),
            &track_defaults.numbering,
            Some(TrackNumbering::default())
        );

        let platform_integration = OptionData::without_default_chain2(
            id.for_setting(SettingId::PlatformIntegration),
            &track_defaults.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast_explicit = OptionData::without_default_chain2(
            id.for_setting(SettingId::PodcastExplicit),
            &track_defaults.podcast_explicit,
            Some(false)
        );

        let price = OptionData::without_default_chain2(
            id.for_setting(SettingId::Price),
            &track_defaults.price,
            Some(Price::default())
        );

        let streaming_quality = OptionData::without_default_chain2(
            id.for_setting(SettingId::StreamingQuality),
            &track_defaults.streaming_quality,
            Some(StreamingQuality::default())
        );

        let tags = OptionData::without_default_chain2(
            id.for_setting(SettingId::Tags),
            &track_defaults.tags,
            Some(TagAgenda::default())
        );

        let theme = ThemeOptionsData::without_default_chains(
            &id,
            &track_defaults.theme
        );

        TrackDefaultsData {
            copy_link,
            download_access,
            download_codes,
            download_formats,
            more_label,
            numbering,
            platform_integration,
            podcast_explicit,
            price,
            streaming_quality,
            tags,
            theme
        }
    }
}
