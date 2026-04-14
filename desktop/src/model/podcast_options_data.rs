// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    PodcastDefaultChains,
    PodcastDefaults,
    PodcastOptions
};

use crate::{
    IdBuilderWithContext,
    OptionData,
    MultiOptionData,
    PodcastOptionsData,
    SettingId
};

impl PodcastOptionsData {
    pub fn from_defaults(
        id: &IdBuilderWithContext,
        podcast_default_chains: &PodcastDefaultChains,
        podcast_defaults: &PodcastDefaults
    ) -> PodcastOptionsData {
        let categories = MultiOptionData::with_default_chain(
            &podcast_default_chains.categories,
            id.for_setting(SettingId::PodcastCategory),
            &podcast_defaults.categories
        );

        let explicit = OptionData::with_default_chain(
            &podcast_default_chains.explicit,
            id.for_setting(SettingId::PodcastExplicit),
            &podcast_defaults.explicit,
            Some(false)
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
        let categories = MultiOptionData::with_default_chain(
            &podcast_default_chains.categories,
            id.for_setting(SettingId::PodcastCategory),
            &podcast_options.categories
        );

        let explicit = OptionData::with_default_chain(
            &podcast_default_chains.explicit,
            id.for_setting(SettingId::PodcastExplicit),
            &podcast_options.explicit,
            Some(false)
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
        let categories = MultiOptionData::without_default_chain(
            id.for_setting(SettingId::PodcastCategory),
            &podcast_defaults.categories
        );
        let explicit = OptionData::without_default_chain2(
            id.for_setting(SettingId::PodcastExplicit),
            &podcast_defaults.explicit,
            None
        );

        PodcastOptionsData {
            categories,
            explicit
        }
    }
}
