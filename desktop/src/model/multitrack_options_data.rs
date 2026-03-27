// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    DownloadAccess,
    MultitrackDefaultChains,
    MultitrackOptions,
    Price,
    StreamingQuality,
    TrackNumbering
};

use crate::{
    ContextId,
    IdBuilder,
    MultitrackOptionsData,
    OptionData,
    PodcastOptionsData,
    SettingId,
    SettingVecStringData,
    ThemeOptionsData
};

impl MultitrackOptionsData {
    pub fn with_default_chains(
        id: &IdBuilder,
        multitrack_default_chains: &MultitrackDefaultChains,
        multitrack_options: &MultitrackOptions
    ) -> MultitrackOptionsData {
        let id = id.with_context(ContextId::Locals);

        let copy_link = OptionData::with_default_chain2(
            &multitrack_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &multitrack_options.copy_link,
            Some(true)
        );

        let date = OptionData::without_default_chain(
            id.for_setting(SettingId::Date),
            &multitrack_options.date
        );

        let download_access = OptionData::with_default_chain2(
            &multitrack_default_chains.download_access,
            id.for_setting(SettingId::DownloadAccess),
            &multitrack_options.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = SettingVecStringData::with_default_chain2(
            &multitrack_default_chains.download_codes,
            id.for_setting(SettingId::DownloadCodes),
            &multitrack_options.download_codes,
            None
        );

        let download_formats = OptionData::with_default_chain2(
            &multitrack_default_chains.download_formats,
            id.for_setting(SettingId::DownloadFormats),
            &multitrack_options.download_formats,
            None
        );

        let index_page = OptionData::without_default_chain(
            id.for_setting(SettingId::IndexPage),
            &multitrack_options.index_page
        );

        let m3u = OptionData::with_default_chain2(
            &multitrack_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &multitrack_options.m3u,
            Some(false)
        );

        let more = OptionData::without_default_chain(
            id.for_setting(SettingId::More),
            &multitrack_options.more
        );

        let more_label = OptionData::with_default_chain2(
            &multitrack_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &multitrack_options.more_label,
            None
        );

        let permalink = OptionData::without_default_chain(
            id.for_setting(SettingId::Permalink),
            &multitrack_options.permalink
        );

        let offline = OptionData::without_default_chain(
            id.for_setting(SettingId::Offline),
            &multitrack_options.offline
        );

        let podcast = PodcastOptionsData::from_options(
            &id,
            &multitrack_default_chains.podcast,
            &multitrack_options.podcast
        );

        let price = OptionData::with_default_chain2(
            &multitrack_default_chains.price,
            id.for_setting(SettingId::Price),
            &multitrack_options.price,
            Some(Price::default())
        );

        let streaming_quality = OptionData::with_default_chain2(
            &multitrack_default_chains.streaming_quality,
            id.for_setting(SettingId::StreamingQuality),
            &multitrack_options.streaming_quality,
            Some(StreamingQuality::default())
        );

        let synopsis = OptionData::without_default_chain(
            id.for_setting(SettingId::Synopsis),
            &multitrack_options.synopsis
        );

        let theme = ThemeOptionsData::from_options(
            &id,
            &multitrack_default_chains.theme,
            &multitrack_options.theme
        );

        let title = OptionData::without_default_chain(
            id.for_setting(SettingId::Title),
            &multitrack_options.title
        );

        let track_numbering = OptionData::with_default_chain2(
            &multitrack_default_chains.track_numbering,
            id.for_setting(SettingId::TrackNumbering),
            &multitrack_options.track_numbering,
            Some(TrackNumbering::default())
        );

        let unlisted = OptionData::without_default_chain(
            id.for_setting(SettingId::Unlisted),
            &multitrack_options.unlisted
        );

        MultitrackOptionsData {
            copy_link,
            date,
            download_access,
            download_codes,
            download_formats,
            index_page,
            m3u,
            more,
            more_label,
            offline,
            permalink,
            podcast,
            price,
            streaming_quality,
            synopsis,
            theme,
            title,
            track_numbering,
            unlisted
        }
    }
}

