// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use enolib::Element;

use crate::{
    Cache,
    Context,
    CoverGenerator,
    Emitter,
    EnabledBool,
    Error,
    MaybeScopedSetting,
    Scope,
    Setting,
    SourcePath,
    ThemeFont,
    ThemeMode,
    ThemePaint,
    UnrecognizedOptionError,
    Waveforms
};

#[derive(Clone, Debug)]
pub struct ThemeSettings {
    pub cover_generator: Setting<MaybeScopedSetting, CoverGenerator>,
    pub dark: Setting<MaybeScopedSetting, ThemePaint>,
    pub font: Setting<MaybeScopedSetting, ThemeFont>,
    pub mode: Setting<MaybeScopedSetting, ThemeMode>,
    pub light: Setting<MaybeScopedSetting, ThemePaint>,
    pub round_corners: Setting<MaybeScopedSetting, EnabledBool>,
    pub waveforms: Setting<MaybeScopedSetting, Waveforms>
}

impl ThemeSettings {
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

    pub fn emit(
        &self,
        emitter: &mut Emitter
    ) {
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
        element: &Element,
        explicit_scope: bool,
        key: &str
    ) -> Result<(), UnrecognizedOptionError> {
        match key {
            "theme.cover_generator" => self.cover_generator.from_manifest(element, explicit_scope),
            "theme.dark" => {
                self.dark.from_manifest_extended(
                    cache,
                    context,
                    dir,
                    element,
                    explicit_scope
                )
            }
            "theme.font" => self.font.from_manifest(element, explicit_scope),
            "theme.mode" => self.mode.from_manifest(element, explicit_scope),
            "theme.light" => {
                self.light.from_manifest_extended(
                    cache,
                    context,
                    dir,
                    element,
                    explicit_scope
                )
            }
            "theme.round_corners" => self.round_corners.from_manifest(element, explicit_scope),
            "theme.waveforms" => self.waveforms.from_manifest(element, explicit_scope),
            _ => {
                let error = UnrecognizedOptionError::bad_key(ThemeSettings::ALLOWED_KEYS);
                return Err(error);
            }
        }

        Ok(())
    }

    pub fn new(scope: Scope) -> ThemeSettings {
        ThemeSettings {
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
