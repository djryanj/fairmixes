// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    DownloadAccess,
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

        let copy_link = OptionData::with_default_chain2(
            &track_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &track_defaults.copy_link,
            Some(true)
        );

        let download_access = OptionData::with_default_chain2(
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

        let download_formats = OptionData::with_default_chain2(
            &track_default_chains.download_formats,
            id.for_setting(SettingId::DownloadFormats),
            &track_defaults.download_formats,
            None
        );

        let more_label = OptionData::with_default_chain2(
            &track_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &track_defaults.more_label,
            None
        );

        let podcast_explicit = OptionData::with_default_chain2(
            &track_default_chains.podcast_explicit,
            id.for_setting(SettingId::PodcastExplicit),
            &track_defaults.podcast_explicit,
            None
        );

        let price = OptionData::with_default_chain2(
            &track_default_chains.price,
            id.for_setting(SettingId::Price),
            &track_defaults.price,
            Some(Price::default())
        );

        let streaming_quality = OptionData::with_default_chain2(
            &track_default_chains.streaming_quality,
            id.for_setting(SettingId::StreamingQuality),
            &track_defaults.streaming_quality,
            Some(StreamingQuality::default())
        );

        let tags = OptionData::with_default_chain2(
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

        let track_numbering = OptionData::with_default_chain2(
            &track_default_chains.track_numbering,
            id.for_setting(SettingId::TrackNumbering),
            &track_defaults.track_numbering,
            Some(TrackNumbering::default())
        );

        TrackDefaultsData {
            copy_link,
            download_access,
            download_codes,
            download_formats,
            more_label,
            podcast_explicit,
            price,
            streaming_quality,
            tags,
            theme,
            track_numbering
        }
    }

    pub fn without_default_chains(
        id: &IdBuilder,
        track_defaults: &TrackDefaults
    ) -> TrackDefaultsData {
        let id = id.with_context(ContextId::TrackDefaults);

        let copy_link = OptionData::without_default_chain(
            id.for_setting(SettingId::CopyLink),
            &track_defaults.copy_link
        );

        let download_access = OptionData::without_default_chain(
            id.for_setting(SettingId::DownloadAccess),
            &track_defaults.download_access
        );

        let download_codes = SettingVecStringData::without_default_chain(
            id.for_setting(SettingId::DownloadCodes),
            &track_defaults.download_codes
        );

        let download_formats = OptionData::without_default_chain(
            id.for_setting(SettingId::DownloadFormats),
            &track_defaults.download_formats
        );

        let more_label = OptionData::without_default_chain(
            id.for_setting(SettingId::MoreLabel),
            &track_defaults.more_label
        );

        let podcast_explicit = OptionData::without_default_chain(
            id.for_setting(SettingId::PodcastExplicit),
            &track_defaults.podcast_explicit
        );

        let price = OptionData::without_default_chain(
            id.for_setting(SettingId::Price),
            &track_defaults.price
        );

        let streaming_quality = OptionData::without_default_chain(
            id.for_setting(SettingId::StreamingQuality),
            &track_defaults.streaming_quality
        );

        let tags = OptionData::without_default_chain(
            id.for_setting(SettingId::Tags),
            &track_defaults.tags
        );

        let theme = ThemeOptionsData::without_default_chains(
            &id,
            &track_defaults.theme
        );

        let track_numbering = OptionData::without_default_chain(
            id.for_setting(SettingId::TrackNumbering),
            &track_defaults.track_numbering
        );

        TrackDefaultsData {
            copy_link,
            download_access,
            download_codes,
            download_formats,
            more_label,
            podcast_explicit,
            price,
            streaming_quality,
            tags,
            theme,
            track_numbering
        }
    }
}
