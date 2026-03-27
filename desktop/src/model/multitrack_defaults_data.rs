// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    DownloadAccess,
    MultitrackDefaultChains,
    MultitrackDefaults,
    Price,
    StreamingQuality,
    TrackNumbering
};

use crate::{
    ContextId,
    IdBuilder,
    MultitrackDefaultsData,
    OptionData,
    PodcastOptionsData,
    SettingId,
    SettingVecStringData,
    ThemeOptionsData
};

impl MultitrackDefaultsData {
    pub fn with_default_chains(
        id: &IdBuilder,
        multitrack_default_chains: &MultitrackDefaultChains,
        multitrack_defaults: &MultitrackDefaults
    ) -> MultitrackDefaultsData {
        let id = id.with_context(ContextId::MultitrackDefaults);

        let copy_link = OptionData::with_default_chain2(
            &multitrack_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &multitrack_defaults.copy_link,
            Some(true)
        );

        let download_access = OptionData::with_default_chain2(
            &multitrack_default_chains.download_access,
            id.for_setting(SettingId::DownloadAccess),
            &multitrack_defaults.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = SettingVecStringData::with_default_chain2(
            &multitrack_default_chains.download_codes,
            id.for_setting(SettingId::DownloadCodes),
            &multitrack_defaults.download_codes,
            None
        );

        let download_formats = OptionData::with_default_chain2(
            &multitrack_default_chains.download_formats,
            id.for_setting(SettingId::DownloadFormats),
            &multitrack_defaults.download_formats,
            None
        );

        let m3u = OptionData::with_default_chain2(
            &multitrack_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &multitrack_defaults.m3u,
            Some(false)
        );

        let more_label = OptionData::with_default_chain2(
            &multitrack_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &multitrack_defaults.more_label,
            None
        );

        let podcast = PodcastOptionsData::from_defaults(
            &id,
            &multitrack_default_chains.podcast,
            &multitrack_defaults.podcast
        );

        let price = OptionData::with_default_chain2(
            &multitrack_default_chains.price,
            id.for_setting(SettingId::Price),
            &multitrack_defaults.price,
            Some(Price::default())
        );

        let streaming_quality = OptionData::with_default_chain2(
            &multitrack_default_chains.streaming_quality,
            id.for_setting(SettingId::StreamingQuality),
            &multitrack_defaults.streaming_quality,
            Some(StreamingQuality::default())
        );

        let theme = ThemeOptionsData::from_defaults(
            &id,
            &multitrack_default_chains.theme,
            &multitrack_defaults.theme
        );

        let track_numbering = OptionData::with_default_chain2(
            &multitrack_default_chains.track_numbering,
            id.for_setting(SettingId::TrackNumbering),
            &multitrack_defaults.track_numbering,
            Some(TrackNumbering::default())
        );

        MultitrackDefaultsData {
            copy_link,
            download_access,
            download_codes,
            download_formats,
            m3u,
            more_label,
            podcast,
            price,
            streaming_quality,
            theme,
            track_numbering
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
            Some(true)
        );

        let download_access = OptionData::without_default_chain2(
            id.for_setting(SettingId::DownloadAccess),
            &multitrack_defaults.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = SettingVecStringData::without_default_chain2(
            id.for_setting(SettingId::DownloadCodes),
            &multitrack_defaults.download_codes,
            None
        );

        let download_formats = OptionData::without_default_chain2(
            id.for_setting(SettingId::DownloadFormats),
            &multitrack_defaults.download_formats,
            None
        );

        let m3u = OptionData::without_default_chain2(
            id.for_setting(SettingId::M3u),
            &multitrack_defaults.m3u,
            Some(false)
        );

        let more_label = OptionData::without_default_chain2(
            id.for_setting(SettingId::MoreLabel),
            &multitrack_defaults.more_label,
            None
        );

        let price = OptionData::without_default_chain2(
            id.for_setting(SettingId::Price),
            &multitrack_defaults.price,
            Some(Price::default())
        );

        let streaming_quality = OptionData::without_default_chain2(
            id.for_setting(SettingId::StreamingQuality),
            &multitrack_defaults.streaming_quality,
            Some(StreamingQuality::default())
        );

        let podcast = PodcastOptionsData::without_default_chains(
            &id,
            &multitrack_defaults.podcast
        );

        let theme = ThemeOptionsData::without_default_chains(
            &id,
            &multitrack_defaults.theme
        );

        let track_numbering = OptionData::without_default_chain2(
            id.for_setting(SettingId::TrackNumbering),
            &multitrack_defaults.track_numbering,
            Some(TrackNumbering::default())
        );

        MultitrackDefaultsData {
            copy_link,
            download_access,
            download_codes,
            download_formats,
            m3u,
            more_label,
            podcast,
            price,
            streaming_quality,
            theme,
            track_numbering
        }
    }
}
