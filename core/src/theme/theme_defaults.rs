// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use enolib::RootElement;

use crate::{
    Cache,
    Context,
    CoverGenerator,
    DefaultChain,
    Emitter,
    EnabledBool,
    Error,
    Origin,
    Scope,
    ScopedSetting,
    Setting,
    SourcePath,
    ThemeFont,
    ThemeMode,
    ThemePaint,
    UnrecognizedOptionError,
    Waveforms
};

#[derive(Clone, Debug)]
pub struct ThemeDefaultChains {
    pub cover_generator: DefaultChain<CoverGenerator>,
    pub dark: DefaultChain<ThemePaint>,
    pub font: DefaultChain<ThemeFont>,
    pub mode: DefaultChain<ThemeMode>,
    pub light: DefaultChain<ThemePaint>,
    pub round_corners: DefaultChain<EnabledBool>,
    pub waveforms: DefaultChain<Waveforms>
}

#[derive(Clone, Debug)]
pub struct ThemeDefaults {
    pub cover_generator: Setting<ScopedSetting, CoverGenerator>,
    pub dark: Setting<ScopedSetting, ThemePaint>,
    pub font: Setting<ScopedSetting, ThemeFont>,
    pub mode: Setting<ScopedSetting, ThemeMode>,
    pub light: Setting<ScopedSetting, ThemePaint>,
    pub round_corners: Setting<ScopedSetting, EnabledBool>,
    pub waveforms: Setting<ScopedSetting, Waveforms>
}

impl ThemeDefaultChains {
    pub fn merge(
        &self,
        defaults: &ThemeDefaults,
        origin: &Origin
    ) -> ThemeDefaultChains {
        ThemeDefaultChains {
            cover_generator: self.cover_generator.merge(&defaults.cover_generator, origin),
            dark: self.dark.merge(&defaults.dark, origin),
            font: self.font.merge(&defaults.font, origin),
            mode: self.mode.merge(&defaults.mode, origin),
            light: self.light.merge(&defaults.light, origin),
            round_corners: self.round_corners.merge(&defaults.round_corners, origin),
            waveforms: self.waveforms.merge(&defaults.waveforms, origin)
        }
    }

    pub fn new() -> ThemeDefaultChains {
        ThemeDefaultChains {
            cover_generator: DefaultChain::new(),
            dark: DefaultChain::new(),
            font: DefaultChain::new(),
            mode: DefaultChain::new(),
            light: DefaultChain::new(),
            round_corners: DefaultChain::new(),
            waveforms: DefaultChain::new()
        }
    }

    pub fn push_defaults(
        &mut self,
        defaults: &ThemeDefaults,
        origin: &Origin
    ) {
        self.cover_generator.push(&defaults.cover_generator, origin);
        self.dark.push(&defaults.dark, origin);
        self.font.push(&defaults.font, origin);
        self.mode.push(&defaults.mode, origin);
        self.light.push(&defaults.light, origin);
        self.round_corners.push(&defaults.round_corners, origin);
        self.waveforms.push(&defaults.waveforms, origin);
    }
}

impl ThemeDefaults {
    pub const ALLOWED_KEYS: &[&str] = &[
        "theme.cover_generator",
        "theme.dark",
        "theme.font",
        "theme.mode",
        "theme.light",
        "theme.round_corners",
        "theme.waveforms"
    ];

    pub fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.cover_generator.collect_errors(errors, source_path);
        self.dark.collect_errors(errors, source_path);
        self.font.collect_errors(errors, source_path);
        self.mode.collect_errors(errors, source_path);
        self.light.collect_errors(errors, source_path);
        self.round_corners.collect_errors(errors, source_path);
        self.waveforms.collect_errors(errors, source_path);
    }

    pub fn count_errors(&self, count: &mut usize) {
        self.cover_generator.count_errors(count);
        self.dark.count_errors(count);
        self.font.count_errors(count);
        self.mode.count_errors(count);
        self.light.count_errors(count);
        self.round_corners.count_errors(count);
        self.waveforms.count_errors(count);
    }

    pub fn emit(&self, emitter: &mut Emitter) {
        self.cover_generator.emit(emitter);
        self.dark.emit(emitter);
        self.font.emit(emitter);
        self.mode.emit(emitter);
        self.light.emit(emitter);
        self.round_corners.emit(emitter);
        self.waveforms.emit(emitter);
    }

    pub fn from_manifest_extended(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &dyn RootElement,
        key: &str
    ) -> Result<(), UnrecognizedOptionError> {
        match key {
            "theme.cover_generator" => self.cover_generator.from_manifest(element),
            "theme.dark" => {
                self.dark.from_manifest_extended(
                    cache,
                    context,
                    dir,
                    element
                )
            }
            "theme.font" => self.font.from_manifest(element),
            "theme.mode" => self.mode.from_manifest(element),
            "theme.light" => {
                self.light.from_manifest_extended(
                    cache,
                    context,
                    dir,
                    element
                )
            }
            "theme.round_corners" => self.round_corners.from_manifest(element),
            "theme.waveforms" => self.waveforms.from_manifest(element),
            _ => {
                let error = UnrecognizedOptionError::bad_key(ThemeDefaults::ALLOWED_KEYS);
                return Err(error);
            }
        }

        Ok(())
    }

    pub fn new(scope: Scope) -> ThemeDefaults {
        ThemeDefaults {
            cover_generator: Setting::new("theme.cover_generator", scope),
            dark: Setting::new("theme.dark", scope),
            font: Setting::new("theme.font", scope),
            mode: Setting::new("theme.mode", scope),
            light: Setting::new("theme.light", scope),
            round_corners: Setting::new("theme.round_corners", scope),
            waveforms: Setting::new("theme.waveforms", scope)
        }
    }
}
