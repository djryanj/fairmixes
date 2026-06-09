// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    PodcastDefaultChains,
    PodcastDefaults,
    PodcastSettings,
    YesBool
};

use crate::{
    IdBuilderWithContext,
    OptionData,
    PodcastSettingsData,
    SettingId
};

impl PodcastSettingsData {
    pub fn from_defaults(
        id: &IdBuilderWithContext,
        podcast_default_chains: &PodcastDefaultChains,
        podcast_defaults: &PodcastDefaults
    ) -> PodcastSettingsData {
        let categories = OptionData::with_default_chain_and_system_default(
            &podcast_default_chains.categories,
            id.for_setting(SettingId::PodcastCategories),
            &podcast_defaults.categories,
            None
        );

        let explicit = OptionData::with_default_chain_and_system_default(
            &podcast_default_chains.explicit,
            id.for_setting(SettingId::PodcastExplicit),
            &podcast_defaults.explicit,
            Some(YesBool::No)
        );

        PodcastSettingsData {
            categories,
            explicit
        }
    }

    pub fn from_options(
        id: &IdBuilderWithContext,
        podcast_default_chains: &PodcastDefaultChains,
        podcast_settings: &PodcastSettings
    ) -> PodcastSettingsData {
        let categories = OptionData::with_default_chain_and_system_default(
            &podcast_default_chains.categories,
            id.for_setting(SettingId::PodcastCategories),
            &podcast_settings.categories,
            None
        );

        let explicit = OptionData::with_default_chain_and_system_default(
            &podcast_default_chains.explicit,
            id.for_setting(SettingId::PodcastExplicit),
            &podcast_settings.explicit,
            Some(YesBool::No)
        );

        PodcastSettingsData {
            categories,
            explicit
        }
    }

    pub fn without_default_chains(
        id: &IdBuilderWithContext,
        podcast_defaults: &PodcastDefaults
    ) -> PodcastSettingsData {
        let categories = OptionData::with_system_default(
            id.for_setting(SettingId::PodcastCategories),
            &podcast_defaults.categories,
            None
        );
        let explicit = OptionData::with_system_default(
            id.for_setting(SettingId::PodcastExplicit),
            &podcast_defaults.explicit,
            Some(YesBool::No)
        );

        PodcastSettingsData {
            categories,
            explicit
        }
    }

    pub fn without_any_defaults(
        id: &IdBuilderWithContext,
        podcast_defaults: &PodcastDefaults
    ) -> PodcastSettingsData {
        let categories = OptionData::without_any_defaults(
            id.for_setting(SettingId::PodcastCategories),
            &podcast_defaults.categories
        );
        let explicit = OptionData::without_any_defaults(
            id.for_setting(SettingId::PodcastExplicit),
            &podcast_defaults.explicit
        );

        PodcastSettingsData {
            categories,
            explicit
        }
    }
}
