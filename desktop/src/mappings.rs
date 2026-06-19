// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::ComponentHandle;

use crate::{
    ActiveSection,
    EditorWindow,
    Globals,
    OriginScope,
    SettingId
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
            SettingId::Aliases => ActiveSection::General,
            SettingId::ArtistAttribution => ActiveSection::General,
            SettingId::Artists => {
                match origin_scope {
                    OriginScope::Artist => unreachable!(),
                    OriginScope::Catalog => unreachable!(),
                    OriginScope::Multitrack => ActiveSection::General,
                    OriginScope::NotApplicable => unreachable!(),
                    OriginScope::Track => ActiveSection::General,
                    OriginScope::Universal => ActiveSection::MultitrackAndTrack
                }
            }
            SettingId::Assets => ActiveSection::AssetsAndMetadata,
            SettingId::BaseUrl => ActiveSection::General,
            SettingId::CacheOptimization => ActiveSection::Advanced,
            SettingId::CleanUrls => ActiveSection::Advanced,
            SettingId::CopyLink => ActiveSection::General,
            SettingId::Cover => ActiveSection::Cover,
            SettingId::CoverDescription => ActiveSection::Cover,
            SettingId::DisableFaircampSignature => ActiveSection::Advanced,
            SettingId::DisableFavicon => ActiveSection::AssetsAndMetadata,
            SettingId::DownloadAccess => ActiveSection::Downloads,
            SettingId::DownloadCodes => ActiveSection::Downloads,
            SettingId::DownloadFormats => ActiveSection::Downloads,
            SettingId::DownloadLinks => ActiveSection::Downloads,
            SettingId::Embedding => ActiveSection::General,
            SettingId::ExternalPage => ActiveSection::General,
            SettingId::ExtraDownloads => ActiveSection::Downloads,
            SettingId::ExtrasLabel => ActiveSection::Downloads,
            SettingId::FalseAliases => ActiveSection::General,
            SettingId::Feeds => ActiveSection::FeedsAndPlaylists,
            SettingId::Homepage => ActiveSection::Visibility,
            SettingId::Image => ActiveSection::Image,
            SettingId::ImageDescription => ActiveSection::Image,
            SettingId::Language => ActiveSection::General,
            SettingId::Links => ActiveSection::Links,
            SettingId::LocalPage => ActiveSection::Visibility,
            SettingId::M3u => ActiveSection::FeedsAndPlaylists,
            SettingId::Metadata => ActiveSection::AssetsAndMetadata,
            SettingId::More => ActiveSection::SynopsisAndMore,
            SettingId::MoreLabel => ActiveSection::General,
            SettingId::Name => ActiveSection::General,
            SettingId::Number => ActiveSection::General,
            SettingId::Numbering => ActiveSection::General,
            SettingId::Offline => ActiveSection::Visibility,
            SettingId::Order => ActiveSection::General,
            SettingId::PaymentInfo => ActiveSection::Downloads,
            SettingId::Permalink => ActiveSection::General,
            SettingId::PlatformIntegration => ActiveSection::General,
            SettingId::PodcastCategories => ActiveSection::Podcast,
            SettingId::PodcastExplicit => ActiveSection::Podcast,
            SettingId::Presentation => ActiveSection::General,
            SettingId::Price => ActiveSection::Downloads,
            SettingId::Published => ActiveSection::General,
            SettingId::Released => ActiveSection::General,
            SettingId::Searchable => ActiveSection::Visibility,
            SettingId::Streamable => ActiveSection::General,
            SettingId::SpeedControls => ActiveSection::General,
            SettingId::StreamingQuality => ActiveSection::General,
            SettingId::Synopsis => ActiveSection::SynopsisAndMore,
            SettingId::Tags => ActiveSection::General,
            SettingId::ThemeCoverGenerator => ActiveSection::Theme,
            SettingId::ThemeDark => ActiveSection::Theme,
            SettingId::ThemeFont => ActiveSection::Theme,
            SettingId::ThemeLight => ActiveSection::Theme,
            SettingId::ThemeMode => ActiveSection::Theme,
            SettingId::ThemePaint => ActiveSection::Theme,
            SettingId::ThemeRoundCorners => ActiveSection::Theme,
            SettingId::ThemeWaveforms => ActiveSection::Theme,
            SettingId::Title => ActiveSection::General,
            SettingId::Unlisted => ActiveSection::Visibility,
            SettingId::UnlockInfo => ActiveSection::Downloads,
            SettingId::Updated => ActiveSection::General,
            SettingId::UrlSeed => ActiveSection::Advanced
        }
    });
}
