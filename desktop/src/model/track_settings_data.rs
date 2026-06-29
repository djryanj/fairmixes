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
    TagMeta,
    TrackDefaultChains,
    TrackNumbering,
    TrackSettings,
    YesBool
};

use crate::{
    ContextId,
    IdBuilder,
    OptionData,
    SettingId,
    TagSettingsData,
    ThemeSettingsData,
    TrackSettingsData
};

use super::{default_extras_label, default_more_label};

impl TrackSettingsData {
    pub fn from_options(
        id: &IdBuilder,
        tag_meta: Option<&TagMeta>,
        track_default_chains: &TrackDefaultChains,
        track_settings: &TrackSettings
    ) -> TrackSettingsData {
        let id = id.with_context(ContextId::TrackSettings);

        let artists_tag_default = tag_meta
            .as_ref()
            .and_then(|tag_meta| {
                let artists = tag_meta.artists();

                if artists.is_empty() {
                    None
                } else {
                    Some(artists.to_vec())
                }
            });

        let artists = OptionData::with_default_chain_and_tag_default(
            &track_default_chains.artists,
            id.for_setting(SettingId::Artists),
            &track_settings.artists,
            artists_tag_default.as_ref()
        );

        let copy_link = OptionData::with_default_chain_and_system_default(
            &track_default_chains.copy_link,
            id.for_setting(SettingId::CopyLink),
            &track_settings.copy_link,
            Some(EnabledBool::Enabled)
        );

        let cover = OptionData::without_any_defaults(
            id.for_setting(SettingId::Cover),
            &track_settings.cover
        );

        let cover_description = OptionData::without_any_defaults(
            id.for_setting(SettingId::CoverDescription),
            &track_settings.cover_description
        );

        let discoverable = OptionData::with_default_chain_and_system_default(
            &track_default_chains.discoverable,
            id.for_setting(SettingId::Discoverable),
            &track_settings.discoverable,
            Some(YesBool::Yes)
        );

        let download_access = OptionData::with_default_chain_and_system_default(
            &track_default_chains.download_access,
            id.for_setting(SettingId::DownloadAccess),
            &track_settings.download_access,
            Some(DownloadAccess::Free)
        );

        let download_codes = OptionData::with_default_chain_and_system_default(
            &track_default_chains.download_codes,
            id.for_setting(SettingId::DownloadCodes),
            &track_settings.download_codes,
            None
        );

        let download_formats = OptionData::with_default_chain_and_system_default(
            &track_default_chains.download_formats,
            id.for_setting(SettingId::DownloadFormats),
            &track_settings.download_formats,
            Some(DownloadFormats::None)
        );

        let download_links = OptionData::with_default_chain_and_system_default(
            &track_default_chains.download_links,
            id.for_setting(SettingId::DownloadLinks),
            &track_settings.download_links,
            None
        );

        let embedding = OptionData::with_default_chain_and_system_default(
            &track_default_chains.embedding,
            id.for_setting(SettingId::Embedding),
            &track_settings.embedding,
            Some(EnabledBool::Disabled)
        );

        let external_page = OptionData::without_any_defaults(
            id.for_setting(SettingId::ExternalPage),
            &track_settings.external_page
        );

        let extra_downloads = OptionData::with_default_chain_and_system_default(
            &track_default_chains.extra_downloads,
            id.for_setting(SettingId::ExtraDownloads),
            &track_settings.extra_downloads,
            Some(ExtraDownloads::default())
        );

        let extras_label = OptionData::with_default_chain_and_system_default(
            &track_default_chains.extras_label,
            id.for_setting(SettingId::ExtrasLabel),
            &track_settings.extras_label,
            Some(default_extras_label())
        );

        let homepage = OptionData::without_any_defaults(
            id.for_setting(SettingId::Homepage),
            &track_settings.homepage
        );

        let links = OptionData::without_any_defaults(
            id.for_setting(SettingId::Links),
            &track_settings.links
        );

        let local_page = OptionData::with_default_chain_and_system_default(
            &track_default_chains.local_page,
            id.for_setting(SettingId::LocalPage),
            &track_settings.local_page,
            Some(YesBool::Yes)
        );

        let more = OptionData::without_any_defaults(
            id.for_setting(SettingId::More),
            &track_settings.more
        );

        let more_label = OptionData::with_default_chain_and_system_default(
            &track_default_chains.more_label,
            id.for_setting(SettingId::MoreLabel),
            &track_settings.more_label,
            Some(default_more_label())
        );

        let number_tag_default = tag_meta
            .as_ref()
            .and_then(|tag_meta| tag_meta.number().as_ref());

        let number = OptionData::with_tag_default(
            number_tag_default,
            id.for_setting(SettingId::Number),
            &track_settings.number
        );

        let numbering = OptionData::with_default_chain_and_system_default(
            &track_default_chains.numbering,
            id.for_setting(SettingId::Numbering),
            &track_settings.numbering,
            Some(TrackNumbering::default())
        );

        let offline = OptionData::without_any_defaults(
            id.for_setting(SettingId::Offline),
            &track_settings.offline
        );

        let payment_info = OptionData::with_default_chain_and_system_default(
            &track_default_chains.payment_info,
            id.for_setting(SettingId::PaymentInfo),
            &track_settings.payment_info,
            None
        );

        let permalink = OptionData::without_any_defaults(
            id.for_setting(SettingId::Permalink),
            &track_settings.permalink
        );

        let platform_integration = OptionData::with_default_chain_and_system_default(
            &track_default_chains.platform_integration,
            id.for_setting(SettingId::PlatformIntegration),
            &track_settings.platform_integration,
            Some(PlatformIntegration::default())
        );

        let podcast_explicit = OptionData::with_default_chain_and_system_default(
            &track_default_chains.podcast_explicit,
            id.for_setting(SettingId::PodcastExplicit),
            &track_settings.podcast_explicit,
            Some(YesBool::No)
        );

        let price = OptionData::with_default_chain_and_system_default(
            &track_default_chains.price,
            id.for_setting(SettingId::Price),
            &track_settings.price,
            Some(Price::default())
        );

        let published = OptionData::without_any_defaults(
            id.for_setting(SettingId::Published),
            &track_settings.published
        );

        let released = OptionData::without_any_defaults(
            id.for_setting(SettingId::Released),
            &track_settings.released
        );

        let speed_controls = OptionData::with_default_chain_and_system_default(
            &track_default_chains.speed_controls,
            id.for_setting(SettingId::SpeedControls),
            &track_settings.speed_controls,
            Some(EnabledBool::Disabled)
        );

        let streamable = OptionData::with_default_chain_and_system_default(
            &track_default_chains.streamable,
            id.for_setting(SettingId::Streamable),
            &track_settings.streamable,
            Some(YesBool::Yes)
        );

        let streaming_quality = OptionData::with_default_chain_and_system_default(
            &track_default_chains.streaming_quality,
            id.for_setting(SettingId::StreamingQuality),
            &track_settings.streaming_quality,
            Some(StreamingQuality::default())
        );

        let synopsis = OptionData::without_any_defaults(
            id.for_setting(SettingId::Synopsis),
            &track_settings.synopsis
        );

        let tags = TagSettingsData::from_options(
            &id,
            &track_default_chains.tags,
            &track_settings.tags
        );

        let theme = ThemeSettingsData::from_options(
            &id,
            &track_default_chains.theme,
            &track_settings.theme
        );

        let title_tag_default = tag_meta
            .as_ref()
            .and_then(|tag_meta| tag_meta.title().as_ref());

        let title = OptionData::with_tag_default(
            title_tag_default,
            id.for_setting(SettingId::Title),
            &track_settings.title
        );

        let unlisted = OptionData::without_any_defaults(
            id.for_setting(SettingId::Unlisted),
            &track_settings.unlisted
        );

        let unlock_info = OptionData::with_default_chain_and_system_default(
            &track_default_chains.unlock_info,
            id.for_setting(SettingId::UnlockInfo),
            &track_settings.unlock_info,
            None
        );

        let updated = OptionData::without_any_defaults(
            id.for_setting(SettingId::Updated),
            &track_settings.updated
        );

        TrackSettingsData {
            artists,
            copy_link,
            cover,
            cover_description,
            discoverable,
            download_access,
            download_codes,
            download_formats,
            download_links,
            embedding,
            external_page,
            extra_downloads,
            extras_label,
            homepage,
            links,
            local_page,
            more,
            more_label,
            number,
            numbering,
            offline,
            payment_info,
            permalink,
            platform_integration,
            podcast_explicit,
            price,
            published,
            released,
            speed_controls,
            streamable,
            streaming_quality,
            synopsis,
            tags,
            theme,
            title,
            unlisted,
            unlock_info,
            updated
        }
    }
}
