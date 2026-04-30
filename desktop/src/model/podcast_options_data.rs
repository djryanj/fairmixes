// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    PodcastDefaultChains,
    PodcastDefaults,
    PodcastOptions,
    YesBool
};

use crate::{
    IdBuilderWithContext,
    OptionData,
    PodcastOptionsData,
    SettingId
};

impl PodcastOptionsData {
    pub fn from_defaults(
        id: &IdBuilderWithContext,
        podcast_default_chains: &PodcastDefaultChains,
        podcast_defaults: &PodcastDefaults
    ) -> PodcastOptionsData {
        let categories = OptionData::with_default_chain(
            &podcast_default_chains.categories,
            id.for_setting(SettingId::PodcastCategories),
            &podcast_defaults.categories,
            None
        );

        let explicit = OptionData::with_default_chain(
            &podcast_default_chains.explicit,
            id.for_setting(SettingId::PodcastExplicit),
            &podcast_defaults.explicit,
            Some(YesBool::No)
        );

        PodcastOptionsData {
            categories,
            explicit
        }
    }

    pub fn from_options(
        id: &IdBuilderWithContext,
        podcast_default_chains: &PodcastDefaultChains,
        podcast_options: &PodcastOptions
    ) -> PodcastOptionsData {
        let categories = OptionData::with_default_chain(
            &podcast_default_chains.categories,
            id.for_setting(SettingId::PodcastCategories),
            &podcast_options.categories,
            None
        );

        let explicit = OptionData::with_default_chain(
            &podcast_default_chains.explicit,
            id.for_setting(SettingId::PodcastExplicit),
            &podcast_options.explicit,
            Some(YesBool::No)
        );

        PodcastOptionsData {
            categories,
            explicit
        }
    }

    pub fn without_default_chains(
        id: &IdBuilderWithContext,
        podcast_defaults: &PodcastDefaults
    ) -> PodcastOptionsData {
        let categories = OptionData::without_default_chain2(
            id.for_setting(SettingId::PodcastCategories),
            &podcast_defaults.categories,
            None
        );
        let explicit = OptionData::without_default_chain2(
            id.for_setting(SettingId::PodcastExplicit),
            &podcast_defaults.explicit,
            Some(YesBool::No)
        );

        PodcastOptionsData {
            categories,
            explicit
        }
    }
}
