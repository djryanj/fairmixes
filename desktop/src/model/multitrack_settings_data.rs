// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    DownloadAccess,
    DownloadFormats,
    EnabledBool,
    ExtraDownloads,
    Feeds,
    MultitrackDefaultChains,
    MultitrackSettings,
    PlatformIntegration,
    Presentation,
    Price,
    TrackOrder,
    YesBool
};

use crate::{
    ContextId,
    IdBuilder,
    MultitrackSettingsData,
    OptionData,
    PodcastSettingsData,
    SettingId,
    ThemeSettingsData
};

impl MultitrackSettingsData {
    pub fn with_default_chains(
        derived_main_artists: Vec<String>,
        derived_title: Option<String>,
        id: &IdBuilder,
        multitrack_default_chains: &MultitrackDefaultChains,
        multitrack_options: &MultitrackSettings
    ) -> MultitrackSettingsData {
        let id = id.with_context(ContextId::Locals);

        let artists_tag_default = if derived_main_artists.is_empty() {
            None
        } else {
            Some(derived_main_artists)
        };

        let artists = OptionData::with_default_chain_and_tag_default(
            &multitrack_default_chains.artists,
            id.for_setting(SettingId::Artists),
            &multitrack_options.artists,
            artists_tag_default.as_ref()
        );

        let copy_link = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &multitrack_options.copy_link,
            Some(EnabledBool::Enabled)
        );

        let cover = OptionData::without_any_defaults(
            id.for_setting(SettingId::Cover),
            &multitrack_options.cover
        );

        let cover_description = OptionData::without_any_defaults(
            id.for_setting(SettingId::CoverDescription),
            &multitrack_options.cover_description
        );
        let download_access = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.download_access,
            id.for_setting(SettingId::DownloadAccess),
            &multitrack_options.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.download_codes,
            id.for_setting(SettingId::DownloadCodes),
            &multitrack_options.download_codes,
            None
        );

        let download_formats = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.download_formats,
            id.for_setting(SettingId::DownloadFormats),
            &multitrack_options.download_formats,
            Some(DownloadFormats::None)
        );

        let download_links = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.download_links,
            id.for_setting(SettingId::DownloadLinks),
            &multitrack_options.download_links,
            None
        );

        let embedding = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.embedding,
            id.for_setting(SettingId::Embedding),
            &multitrack_options.embedding,
            Some(EnabledBool::Disabled)
        );

        let external_page = OptionData::without_any_defaults(
            id.for_setting(SettingId::ExternalPage),
            &multitrack_options.external_page
        );

        let extra_downloads = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.extra_downloads,
            id.for_setting(SettingId::ExtraDownloads),
            &multitrack_options.extra_downloads,
            Some(ExtraDownloads::default())
        );

        let extras_label = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.extras_label,
            id.for_setting(SettingId::ExtrasLabel),
            &multitrack_options.extras_label,
            None
        );

        let feeds = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.feeds,
            id.for_setting(SettingId::Feeds),
            &multitrack_options.feeds,
            Some(Feeds::default())
        );

        let homepage = OptionData::without_any_defaults(
            id.for_setting(SettingId::Homepage),
            &multitrack_options.homepage
        );

        let links = OptionData::without_any_defaults(
            id.for_setting(SettingId::Links),
            &multitrack_options.links
        );

        let local_page = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.local_page,
            id.for_setting(SettingId::LocalPage),
            &multitrack_options.local_page,
            Some(YesBool::Yes)
        );

        let m3u = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.m3u,
            id.for_setting(SettingId::M3u),
            &multitrack_options.m3u,
            Some(EnabledBool::Disabled)
        );

        let more = OptionData::without_any_defaults(
            id.for_setting(SettingId::More),
            &multitrack_options.more
        );

        let more_label = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &multitrack_options.more_label,
            None
        );

        let permalink = OptionData::without_any_defaults(
            id.for_setting(SettingId::Permalink),
            &multitrack_options.permalink
        );

        let offline = OptionData::without_any_defaults(
            id.for_setting(SettingId::Offline),
            &multitrack_options.offline
        );

        let order = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.order,
            id.for_setting(SettingId::Order),
            &multitrack_options.order,
            Some(TrackOrder::default())
        );

        let payment_info = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.payment_info,
            id.for_setting(SettingId::PaymentInfo),
            &multitrack_options.payment_info,
            None
        );

        let platform_integration = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &multitrack_options.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast = PodcastSettingsData::from_options(
            &id,
            &multitrack_default_chains.podcast,
            &multitrack_options.podcast
        );

        let presentation = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.presentation,
            id.for_setting(SettingId::Presentation),
            &multitrack_options.presentation,
            Some(Presentation::default())
        );

        let price = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.price,
            id.for_setting(SettingId::Price),
            &multitrack_options.price,
            Some(Price::default())
        );

        let published = OptionData::without_any_defaults(
            id.for_setting(SettingId::Published),
            &multitrack_options.published
        );

        let released = OptionData::without_any_defaults(
            id.for_setting(SettingId::Released),
            &multitrack_options.released
        );

        let searchable = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.searchable,
            id.for_setting(SettingId::Searchable),
            &multitrack_options.searchable,
            Some(YesBool::Yes)
        );

        let synopsis = OptionData::without_any_defaults(
            id.for_setting(SettingId::Synopsis),
            &multitrack_options.synopsis
        );

        let theme = ThemeSettingsData::from_options(
            &id,
            &multitrack_default_chains.theme,
            &multitrack_options.theme
        );

        let title = OptionData::with_tag_default(
            derived_title.as_ref(),
            id.for_setting(SettingId::Title),
            &multitrack_options.title
        );

        let unlisted = OptionData::without_any_defaults(
            id.for_setting(SettingId::Unlisted),
            &multitrack_options.unlisted
        );

        let unlock_info = OptionData::with_default_chain_and_system_default(
            &multitrack_default_chains.unlock_info,
            id.for_setting(SettingId::UnlockInfo),
            &multitrack_options.unlock_info,
            None
        );

        let updated = OptionData::without_any_defaults(
            id.for_setting(SettingId::Updated),
            &multitrack_options.updated
        );

        MultitrackSettingsData {
            artists,
            copy_link,
            cover,
            cover_description,
            download_access,
            download_codes,
            download_formats,
            download_links,
            embedding,
            external_page,
            extra_downloads,
            extras_label,
            feeds,
            homepage,
            links,
            local_page,
            m3u,
            more,
            more_label,
            offline,
            order,
            payment_info,
            permalink,
            platform_integration,
            podcast,
            presentation,
            price,
            published,
            released,
            searchable,
            synopsis,
            theme,
            title,
            unlisted,
            unlock_info,
            updated
        }
    }
}

