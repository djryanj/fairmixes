// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    ThemeDefaultChains,
    ThemeDefaults,
    ThemeMode,
    ThemeOptions,
    Waveforms
};

use crate::{
    IdBuilderWithContext,
    OptionData,
    SettingId,
    ThemeOptionsData
};

impl ThemeOptionsData {
    pub fn from_defaults(
        id: &IdBuilderWithContext,
        theme_default_chains: &ThemeDefaultChains,
        theme_defaults: &ThemeDefaults
    ) -> ThemeOptionsData {
        let mode = OptionData::with_default_chain2(
            &theme_default_chains.mode,
            id.for_setting(SettingId::ThemeMode),
            &theme_defaults.mode,
            Some(ThemeMode::default())
        );

        let round_corners = OptionData::with_default_chain2(
            &theme_default_chains.round_corners,
            id.for_setting(SettingId::ThemeRoundCorners),
            &theme_defaults.round_corners,
            Some(false)
        );

        let waveforms = OptionData::with_default_chain2(
            &theme_default_chains.waveforms,
            id.for_setting(SettingId::ThemeWaveforms),
            &theme_defaults.waveforms,
            Some(Waveforms::default())
        );

        ThemeOptionsData {
            mode,
            round_corners,
            waveforms
        }
    }

    pub fn from_options(
        id: &IdBuilderWithContext,
        theme_default_chains: &ThemeDefaultChains,
        theme_options: &ThemeOptions
    ) -> ThemeOptionsData {
        let mode = OptionData::with_default_chain2(
            &theme_default_chains.mode,
            id.for_setting(SettingId::ThemeMode),
            &theme_options.mode,
            Some(ThemeMode::default())
        );

        let round_corners = OptionData::with_default_chain2(
            &theme_default_chains.round_corners,
            id.for_setting(SettingId::ThemeRoundCorners),
            &theme_options.round_corners,
            Some(false)
        );

        let waveforms = OptionData::with_default_chain2(
            &theme_default_chains.waveforms,
            id.for_setting(SettingId::ThemeWaveforms),
            &theme_options.waveforms,
            Some(Waveforms::default())
        );

        ThemeOptionsData {
            mode,
            round_corners,
            waveforms
        }
    }

    pub fn without_default_chains(
        id: &IdBuilderWithContext,
        theme_defaults: &ThemeDefaults
    ) -> ThemeOptionsData {
        let mode = OptionData::without_default_chain2(
            id.for_setting(SettingId::ThemeMode),
            &theme_defaults.mode,
            Some(ThemeMode::default())
        );

        let round_corners = OptionData::without_default_chain2(
            id.for_setting(SettingId::ThemeRoundCorners),
            &theme_defaults.round_corners,
            Some(false)
        );

        let waveforms = OptionData::without_default_chain2(
            id.for_setting(SettingId::ThemeWaveforms),
            &theme_defaults.waveforms,
            Some(Waveforms::default())
        );

        ThemeOptionsData {
            mode,
            round_corners,
            waveforms
        }
    }
}
