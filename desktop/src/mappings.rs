// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::ComponentHandle;

use crate::{
    EditorWindow,
    Globals,
    OriginScope,
    SettingId,
    SubpaneType
};

pub fn bind(editor_window: &EditorWindow) {
    let globals = editor_window.global::<Globals>();

    globals.on_default_section_for_id_and_origin_scope(move |id, origin_scope| {
        // Some mappings are currently never used but implemented anyway. For
        // instance: Site settings are not default-able but their settings
        // have a SettingId. This function will never be invoked in the
        // current sense of "Take me to the pane where the default for
        // setting X was set". In the future it could be used for a global
        // "Go-to setting X" though, theoretically.
        match id.setting_id {
            SettingId::Aliases => SubpaneType::General,
            SettingId::ArtistAttribution => SubpaneType::General,
            SettingId::Artists => {
                match origin_scope {
                    OriginScope::Artist => unreachable!(),
                    OriginScope::Catalog => unreachable!(),
                    OriginScope::Multitrack => SubpaneType::General,
                    OriginScope::NotApplicable => unreachable!(),
                    OriginScope::Track => SubpaneType::General,
                    OriginScope::Universal => SubpaneType::MultitrackAndTrack
                }
            }
            SettingId::Assets => SubpaneType::AssetsAndMetadata,
            SettingId::BaseUrl => SubpaneType::General,
            SettingId::CacheOptimization => SubpaneType::Advanced,
            SettingId::CleanUrls => SubpaneType::Advanced,
            SettingId::CopyLink => SubpaneType::General,
            SettingId::Cover => SubpaneType::Cover,
            SettingId::CoverDescription => SubpaneType::Cover,
            SettingId::DisableFaircampSignature => SubpaneType::Advanced,
            SettingId::DisableFavicon => SubpaneType::AssetsAndMetadata,
            SettingId::Discoverable => SubpaneType::Visibility,
            SettingId::DownloadAccess => SubpaneType::Downloads,
            SettingId::DownloadCodes => SubpaneType::Downloads,
            SettingId::DownloadFormats => SubpaneType::Downloads,
            SettingId::DownloadLinks => SubpaneType::Downloads,
            SettingId::Embedding => SubpaneType::General,
            SettingId::ExternalPage => SubpaneType::General,
            SettingId::ExtraDownloads => SubpaneType::Downloads,
            SettingId::ExtrasLabel => SubpaneType::Downloads,
            SettingId::FalseAliases => SubpaneType::General,
            SettingId::Feeds => SubpaneType::FeedsAndPlaylists,
            SettingId::Homepage => SubpaneType::Visibility,
            SettingId::Image => SubpaneType::Image,
            SettingId::ImageDescription => SubpaneType::Image,
            SettingId::Language => SubpaneType::General,
            SettingId::Links => SubpaneType::Links,
            SettingId::LocalPage => SubpaneType::Visibility,
            SettingId::M3u => SubpaneType::FeedsAndPlaylists,
            SettingId::Metadata => SubpaneType::AssetsAndMetadata,
            SettingId::More => SubpaneType::SynopsisAndMore,
            SettingId::MoreLabel => SubpaneType::General,
            SettingId::Name => SubpaneType::General,
            SettingId::Number => SubpaneType::General,
            SettingId::Numbering => SubpaneType::General,
            SettingId::Offline => SubpaneType::Visibility,
            SettingId::Order => SubpaneType::General,
            SettingId::PaymentInfo => SubpaneType::Downloads,
            SettingId::Permalink => SubpaneType::General,
            SettingId::PlatformIntegration => SubpaneType::General,
            SettingId::PodcastCategories => SubpaneType::Podcast,
            SettingId::PodcastExplicit => SubpaneType::Podcast,
            SettingId::Presentation => SubpaneType::General,
            SettingId::Price => SubpaneType::Downloads,
            SettingId::Published => SubpaneType::General,
            SettingId::Released => SubpaneType::General,
            SettingId::Streamable => SubpaneType::General,
            SettingId::SpeedControls => SubpaneType::General,
            SettingId::StreamingQuality => SubpaneType::General,
            SettingId::Synopsis => SubpaneType::SynopsisAndMore,
            SettingId::TagsAlbum => SubpaneType::Tags,
            SettingId::TagsAlbumArtist => SubpaneType::Tags,
            SettingId::TagsArtist => SubpaneType::Tags,
            SettingId::TagsImage => SubpaneType::Tags,
            SettingId::TagsMode => SubpaneType::Tags,
            SettingId::TagsTitle => SubpaneType::Tags,
            SettingId::TagsTrack => SubpaneType::Tags,
            SettingId::ThemeCoverGenerator => SubpaneType::Theme,
            SettingId::ThemeDark => SubpaneType::Theme,
            SettingId::ThemeFont => SubpaneType::Theme,
            SettingId::ThemeLight => SubpaneType::Theme,
            SettingId::ThemeMode => SubpaneType::Theme,
            SettingId::ThemePaint => SubpaneType::Theme,
            SettingId::ThemeRoundCorners => SubpaneType::Theme,
            SettingId::ThemeWaveforms => SubpaneType::Theme,
            SettingId::Title => SubpaneType::General,
            SettingId::Unlisted => SubpaneType::Visibility,
            SettingId::UnlockInfo => SubpaneType::Downloads,
            SettingId::Updated => SubpaneType::General,
            SettingId::UrlSeed => SubpaneType::Advanced
        }
    });
}
