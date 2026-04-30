// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    CoverGenerator,
    EnabledBool,
    ThemeDefaultChains,
    ThemeDefaults,
    ThemeFont,
    ThemeMode,
    ThemeOptions,
    ThemePaint,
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
        let cover_generator = OptionData::with_default_chain(
            &theme_default_chains.cover_generator,
            id.for_setting(SettingId::ThemeCoverGenerator),
            &theme_defaults.cover_generator,
            Some(CoverGenerator::default())
        );

        let dark = OptionData::with_default_chain(
            &theme_default_chains.dark,
            id.for_setting(SettingId::ThemeDark),
            &theme_defaults.dark,
            None
        );

        let font = OptionData::with_default_chain(
            &theme_default_chains.font,
            id.for_setting(SettingId::ThemeFont),
            &theme_defaults.font,
            Some(ThemeFont::default())
        );

        let light = OptionData::with_default_chain(
            &theme_default_chains.light,
            id.for_setting(SettingId::ThemeLight),
            &theme_defaults.light,
            None
        );

        let mode = OptionData::with_default_chain(
            &theme_default_chains.mode,
            id.for_setting(SettingId::ThemeMode),
            &theme_defaults.mode,
            Some(ThemeMode::default())
        );

        let round_corners = OptionData::with_default_chain(
            &theme_default_chains.round_corners,
            id.for_setting(SettingId::ThemeRoundCorners),
            &theme_defaults.round_corners,
            Some(EnabledBool::Disabled)
        );

        let waveforms = OptionData::with_default_chain(
            &theme_default_chains.waveforms,
            id.for_setting(SettingId::ThemeWaveforms),
            &theme_defaults.waveforms,
            Some(Waveforms::default())
        );

        ThemeOptionsData {
            cover_generator,
            dark,
            font,
            light,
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
        let cover_generator = OptionData::with_default_chain(
            &theme_default_chains.cover_generator,
            id.for_setting(SettingId::ThemeCoverGenerator),
            &theme_options.cover_generator,
            Some(CoverGenerator::default())
        );

        let dark = OptionData::with_default_chain(
            &theme_default_chains.dark,
            id.for_setting(SettingId::ThemeDark),
            &theme_options.dark,
            None
        );

        let font = OptionData::with_default_chain(
            &theme_default_chains.font,
            id.for_setting(SettingId::ThemeFont),
            &theme_options.font,
            Some(ThemeFont::default())
        );

        let light = OptionData::with_default_chain(
            &theme_default_chains.light,
            id.for_setting(SettingId::ThemeLight),
            &theme_options.light,
            None
        );

        let mode = OptionData::with_default_chain(
            &theme_default_chains.mode,
            id.for_setting(SettingId::ThemeMode),
            &theme_options.mode,
            Some(ThemeMode::default())
        );

        let round_corners = OptionData::with_default_chain(
            &theme_default_chains.round_corners,
            id.for_setting(SettingId::ThemeRoundCorners),
            &theme_options.round_corners,
            Some(EnabledBool::Disabled)
        );

        let waveforms = OptionData::with_default_chain(
            &theme_default_chains.waveforms,
            id.for_setting(SettingId::ThemeWaveforms),
            &theme_options.waveforms,
            Some(Waveforms::default())
        );

        ThemeOptionsData {
            cover_generator,
            dark,
            font,
            light,
            mode,
            round_corners,
            waveforms
        }
    }

    pub fn without_default_chains(
        id: &IdBuilderWithContext,
        theme_defaults: &ThemeDefaults
    ) -> ThemeOptionsData {
        let cover_generator = OptionData::without_default_chain2(
            id.for_setting(SettingId::ThemeCoverGenerator),
            &theme_defaults.cover_generator,
            Some(CoverGenerator::default())
        );

        let dark = OptionData::without_default_chain2(
            id.for_setting(SettingId::ThemeDark),
            &theme_defaults.dark,
            None
        );

        let font = OptionData::without_default_chain2(
            id.for_setting(SettingId::ThemeFont),
            &theme_defaults.font,
            Some(ThemeFont::default())
        );

        let light = OptionData::without_default_chain2(
            id.for_setting(SettingId::ThemeLight),
            &theme_defaults.light,
            None
        );

        let mode = OptionData::without_default_chain2(
            id.for_setting(SettingId::ThemeMode),
            &theme_defaults.mode,
            Some(ThemeMode::default())
        );

        let round_corners = OptionData::without_default_chain2(
            id.for_setting(SettingId::ThemeRoundCorners),
            &theme_defaults.round_corners,
            Some(EnabledBool::Disabled)
        );

        let waveforms = OptionData::without_default_chain2(
            id.for_setting(SettingId::ThemeWaveforms),
            &theme_defaults.waveforms,
            Some(Waveforms::default())
        );

        ThemeOptionsData {
            cover_generator,
            dark,
            font,
            light,
            mode,
            round_corners,
            waveforms
        }
    }
}
