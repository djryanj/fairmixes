// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{EnabledBool, SiteSettings};

use crate::{
    ContextId,
    IdBuilder,
    OptionData,
    SettingId,
    SiteSettingsData
};

impl SiteSettingsData {
    pub fn from(
        id: &IdBuilder,
        site_settings: &SiteSettings
    ) -> SiteSettingsData {
        let id = id.with_context(ContextId::Locals);

        let artist_attribution = OptionData::with_system_default(
            id.for_setting(SettingId::ArtistAttribution),
            &site_settings.artist_attribution,
            Some(EnabledBool::Enabled)
        );

        let assets = OptionData::without_any_defaults(
            id.for_setting(SettingId::Assets),
            &site_settings.assets
        );

        let base_url = OptionData::without_any_defaults(
            id.for_setting(SettingId::BaseUrl),
            &site_settings.base_url
        );

        // TODO: Shouldn't this be disable_clean_urls?
        let clean_urls = OptionData::without_any_defaults(
            id.for_setting(SettingId::CleanUrls),
            &site_settings.clean_urls
        );

        let disable_faircamp_signature = OptionData::without_any_defaults(
            id.for_setting(SettingId::DisableFaircampSignature),
            &site_settings.disable_faircamp_signature
        );

        let disable_favicon = OptionData::without_any_defaults(
            id.for_setting(SettingId::DisableFavicon),
            &site_settings.disable_favicon
        );

        let language = OptionData::with_system_default(
            id.for_setting(SettingId::Language),
            &site_settings.language,
            Some(String::from("en"))
        );

        let links = OptionData::without_any_defaults(
            id.for_setting(SettingId::Links),
            &site_settings.links
        );

        let metadata = OptionData::without_any_defaults(
            id.for_setting(SettingId::Metadata),
            &site_settings.metadata
        );

        let title = OptionData::without_any_defaults(
            id.for_setting(SettingId::Title),
            &site_settings.title
        );

        let url_seed = OptionData::without_any_defaults(
            id.for_setting(SettingId::UrlSeed),
            &site_settings.url_seed
        );

        SiteSettingsData {
            artist_attribution,
            assets,
            base_url,
            clean_urls,
            disable_faircamp_signature,
            disable_favicon,
            language,
            links,
            metadata,
            title,
            url_seed
        }
    }
}
