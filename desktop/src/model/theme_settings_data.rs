// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
    CoverGenerator,
    EnabledBool,
    ThemeDefaultChains,
    ThemeDefaults,
    ThemeFont,
    ThemeMode,
    ThemeSettings,
    Waveforms
};

use crate::{
    IdBuilderWithContext,
    OptionData,
    SettingId,
    ThemeSettingsData
};

impl ThemeSettingsData {
    pub fn from_defaults(
        id: &IdBuilderWithContext,
        theme_default_chains: &ThemeDefaultChains,
        theme_defaults: &ThemeDefaults
    ) -> ThemeSettingsData {
        let cover_generator = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.cover_generator,
            id.for_setting(SettingId::ThemeCoverGenerator),
            &theme_defaults.cover_generator,
            Some(CoverGenerator::default())
        );

        let dark = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.dark,
            id.for_setting(SettingId::ThemeDark),
            &theme_defaults.dark,
            None
        );

        let font = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.font,
            id.for_setting(SettingId::ThemeFont),
            &theme_defaults.font,
            Some(ThemeFont::default())
        );

        let light = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.light,
            id.for_setting(SettingId::ThemeLight),
            &theme_defaults.light,
            None
        );

        let mode = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.mode,
            id.for_setting(SettingId::ThemeMode),
            &theme_defaults.mode,
            Some(ThemeMode::default())
        );

        let round_corners = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.round_corners,
            id.for_setting(SettingId::ThemeRoundCorners),
            &theme_defaults.round_corners,
            Some(EnabledBool::Disabled)
        );

        let waveforms = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.waveforms,
            id.for_setting(SettingId::ThemeWaveforms),
            &theme_defaults.waveforms,
            Some(Waveforms::default())
        );

        ThemeSettingsData {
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
        theme_settings: &ThemeSettings
    ) -> ThemeSettingsData {
        let cover_generator = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.cover_generator,
            id.for_setting(SettingId::ThemeCoverGenerator),
            &theme_settings.cover_generator,
            Some(CoverGenerator::default())
        );

        let dark = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.dark,
            id.for_setting(SettingId::ThemeDark),
            &theme_settings.dark,
            None
        );

        let font = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.font,
            id.for_setting(SettingId::ThemeFont),
            &theme_settings.font,
            Some(ThemeFont::default())
        );

        let light = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.light,
            id.for_setting(SettingId::ThemeLight),
            &theme_settings.light,
            None
        );

        let mode = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.mode,
            id.for_setting(SettingId::ThemeMode),
            &theme_settings.mode,
            Some(ThemeMode::default())
        );

        let round_corners = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.round_corners,
            id.for_setting(SettingId::ThemeRoundCorners),
            &theme_settings.round_corners,
            Some(EnabledBool::Disabled)
        );

        let waveforms = OptionData::with_default_chain_and_system_default(
            &theme_default_chains.waveforms,
            id.for_setting(SettingId::ThemeWaveforms),
            &theme_settings.waveforms,
            Some(Waveforms::default())
        );

        ThemeSettingsData {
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
    ) -> ThemeSettingsData {
        let cover_generator = OptionData::with_system_default(
            id.for_setting(SettingId::ThemeCoverGenerator),
            &theme_defaults.cover_generator,
            Some(CoverGenerator::default())
        );

        let dark = OptionData::with_system_default(
            id.for_setting(SettingId::ThemeDark),
            &theme_defaults.dark,
            None
        );

        let font = OptionData::with_system_default(
            id.for_setting(SettingId::ThemeFont),
            &theme_defaults.font,
            Some(ThemeFont::default())
        );

        let light = OptionData::with_system_default(
            id.for_setting(SettingId::ThemeLight),
            &theme_defaults.light,
            None
        );

        let mode = OptionData::with_system_default(
            id.for_setting(SettingId::ThemeMode),
            &theme_defaults.mode,
            Some(ThemeMode::default())
        );

        let round_corners = OptionData::with_system_default(
            id.for_setting(SettingId::ThemeRoundCorners),
            &theme_defaults.round_corners,
            Some(EnabledBool::Disabled)
        );

        let waveforms = OptionData::with_system_default(
            id.for_setting(SettingId::ThemeWaveforms),
            &theme_defaults.waveforms,
            Some(Waveforms::default())
        );

        ThemeSettingsData {
            cover_generator,
            dark,
            font,
            light,
            mode,
            round_corners,
            waveforms
        }
    }

    pub fn without_any_defaults(
        id: &IdBuilderWithContext,
        theme_defaults: &ThemeDefaults
    ) -> ThemeSettingsData {
        let cover_generator = OptionData::without_any_defaults(
            id.for_setting(SettingId::ThemeCoverGenerator),
            &theme_defaults.cover_generator
        );

        let dark = OptionData::without_any_defaults(
            id.for_setting(SettingId::ThemeDark),
            &theme_defaults.dark
        );

        let font = OptionData::without_any_defaults(
            id.for_setting(SettingId::ThemeFont),
            &theme_defaults.font
        );

        let light = OptionData::without_any_defaults(
            id.for_setting(SettingId::ThemeLight),
            &theme_defaults.light
        );

        let mode = OptionData::without_any_defaults(
            id.for_setting(SettingId::ThemeMode),
            &theme_defaults.mode
        );

        let round_corners = OptionData::without_any_defaults(
            id.for_setting(SettingId::ThemeRoundCorners),
            &theme_defaults.round_corners
        );

        let waveforms = OptionData::without_any_defaults(
            id.for_setting(SettingId::ThemeWaveforms),
            &theme_defaults.waveforms
        );

        ThemeSettingsData {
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
