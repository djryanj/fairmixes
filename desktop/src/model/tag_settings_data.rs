// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    Retag,
    TagDefaultChains,
    TagDefaults,
    TagMode,
    TagSettings
};

use crate::{
    IdBuilderWithContext,
    OptionData,
    SettingId,
    TagSettingsData
};

impl TagSettingsData {
    pub fn from_defaults(
        id: &IdBuilderWithContext,
        tag_default_chains: &TagDefaultChains,
        tag_defaults: &TagDefaults
    ) -> TagSettingsData {
        let album = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.album,
            id.for_setting(SettingId::TagsAlbum),
            &tag_defaults.album,
            Some(Retag::Auto)
        );

        let album_artist = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.album_artist,
            id.for_setting(SettingId::TagsAlbumArtist),
            &tag_defaults.album_artist,
            Some(Retag::Auto)
        );

        let artist = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.artist,
            id.for_setting(SettingId::TagsArtist),
            &tag_defaults.artist,
            Some(Retag::Auto)
        );

        let image = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.image,
            id.for_setting(SettingId::TagsImage),
            &tag_defaults.image,
            Some(Retag::Omit)
        );

        let mode = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.mode,
            id.for_setting(SettingId::TagsMode),
            &tag_defaults.mode,
            Some(TagMode::default())
        );

        let title = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.title,
            id.for_setting(SettingId::TagsTitle),
            &tag_defaults.title,
            Some(Retag::Auto)
        );

        let track = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.track,
            id.for_setting(SettingId::TagsTrack),
            &tag_defaults.track,
            Some(Retag::Auto)
        );

        TagSettingsData {
            album,
            album_artist,
            artist,
            image,
            mode,
            title,
            track
        }
    }

    pub fn from_options(
        id: &IdBuilderWithContext,
        tag_default_chains: &TagDefaultChains,
        tag_settings: &TagSettings
    ) -> TagSettingsData {
        let album = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.album,
            id.for_setting(SettingId::TagsAlbum),
            &tag_settings.album,
            Some(Retag::Auto)
        );

        let album_artist = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.album_artist,
            id.for_setting(SettingId::TagsAlbumArtist),
            &tag_settings.album_artist,
            Some(Retag::Auto)
        );

        let artist = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.artist,
            id.for_setting(SettingId::TagsArtist),
            &tag_settings.artist,
            Some(Retag::Auto)
        );

        let image = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.image,
            id.for_setting(SettingId::TagsImage),
            &tag_settings.image,
            Some(Retag::Omit)
        );

        let mode = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.mode,
            id.for_setting(SettingId::TagsMode),
            &tag_settings.mode,
            Some(TagMode::default())
        );

        let title = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.title,
            id.for_setting(SettingId::TagsTitle),
            &tag_settings.title,
            Some(Retag::Auto)
        );

        let track = OptionData::with_default_chain_and_system_default(
            &tag_default_chains.track,
            id.for_setting(SettingId::TagsTrack),
            &tag_settings.track,
            Some(Retag::Auto)
        );

        TagSettingsData {
            album,
            album_artist,
            artist,
            image,
            mode,
            title,
            track
        }
    }

    pub fn without_default_chains(
        id: &IdBuilderWithContext,
        tag_defaults: &TagDefaults
    ) -> TagSettingsData {
        let album = OptionData::with_system_default(
            id.for_setting(SettingId::TagsAlbum),
            &tag_defaults.album,
            Some(Retag::Auto)
        );

        let album_artist = OptionData::with_system_default(
            id.for_setting(SettingId::TagsAlbumArtist),
            &tag_defaults.album_artist,
            Some(Retag::Auto)
        );

        let artist = OptionData::with_system_default(
            id.for_setting(SettingId::TagsArtist),
            &tag_defaults.artist,
            Some(Retag::Auto)
        );

        let image = OptionData::with_system_default(
            id.for_setting(SettingId::TagsImage),
            &tag_defaults.image,
            Some(Retag::Omit)
        );

        let mode = OptionData::with_system_default(
            id.for_setting(SettingId::TagsMode),
            &tag_defaults.mode,
            Some(TagMode::default())
        );

        let title = OptionData::with_system_default(
            id.for_setting(SettingId::TagsTitle),
            &tag_defaults.title,
            Some(Retag::Auto)
        );

        let track = OptionData::with_system_default(
            id.for_setting(SettingId::TagsTrack),
            &tag_defaults.track,
            Some(Retag::Auto)
        );

        TagSettingsData {
            album,
            album_artist,
            artist,
            image,
            mode,
            title,
            track
        }
    }

    pub fn without_any_defaults(
        id: &IdBuilderWithContext,
        tag_defaults: &TagDefaults
    ) -> TagSettingsData {
        let album = OptionData::without_any_defaults(
            id.for_setting(SettingId::TagsAlbum),
            &tag_defaults.album
        );

        let album_artist = OptionData::without_any_defaults(
            id.for_setting(SettingId::TagsAlbumArtist),
            &tag_defaults.album_artist
        );

        let artist = OptionData::without_any_defaults(
            id.for_setting(SettingId::TagsArtist),
            &tag_defaults.artist
        );

        let image = OptionData::without_any_defaults(
            id.for_setting(SettingId::TagsImage),
            &tag_defaults.image
        );

        let mode = OptionData::without_any_defaults(
            id.for_setting(SettingId::TagsMode),
            &tag_defaults.mode
        );

        let title = OptionData::without_any_defaults(
            id.for_setting(SettingId::TagsTitle),
            &tag_defaults.title
        );

        let track = OptionData::without_any_defaults(
            id.for_setting(SettingId::TagsTrack),
            &tag_defaults.track
        );

        TagSettingsData {
            album,
            album_artist,
            artist,
            image,
            mode,
            title,
            track
        }
    }
}
