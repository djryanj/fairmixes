// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::SiteOptions;

use crate::{
    ContextId,
    IdBuilder,
    OptionData,
    SettingId,
    SiteOptionsData
};

impl SiteOptionsData {
    pub fn from(
        id: &IdBuilder,
        site_options: &SiteOptions
    ) -> SiteOptionsData {
        let id = id.with_context(ContextId::Locals);

        let assets = OptionData::without_default_chain(
            id.for_setting(SettingId::Assets),
            &site_options.assets
        );

        let base_url = OptionData::without_default_chain(
            id.for_setting(SettingId::BaseUrl),
            &site_options.base_url
        );

        let clean_urls = OptionData::without_default_chain(
            id.for_setting(SettingId::CleanUrls),
            &site_options.clean_urls
        );

        let disable_favicon = OptionData::without_default_chain(
            id.for_setting(SettingId::DisableFavicon),
            &site_options.disable_favicon
        );

        let language = OptionData::without_default_chain2(
            id.for_setting(SettingId::Language),
            &site_options.language,
            Some(String::from("en"))
        );

        let faircamp_signature = OptionData::without_default_chain(
            id.for_setting(SettingId::FaircampSignature),
            &site_options.faircamp_signature
        );

        let metadata = OptionData::without_default_chain(
            id.for_setting(SettingId::Metadata),
            &site_options.metadata
        );

        let title = OptionData::without_default_chain(
            id.for_setting(SettingId::Title),
            &site_options.title
        );

        SiteOptionsData {
            assets,
            base_url,
            clean_urls,
            disable_favicon,
            faircamp_signature,
            language,
            metadata,
            title
        }
    }
}
