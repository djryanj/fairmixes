// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use enolib::Element;

use crate::{
    Emitter,
    Error,
    MaybeScopedSetting,
    PodcastCategory,
    Scope,
    Setting,
    SourcePath,
    UnrecognizedOptionError,
    YesBool
};

#[derive(Clone, Debug)]
pub struct PodcastSettings {
    pub categories: Setting<MaybeScopedSetting, Vec<PodcastCategory>>,
    pub explicit: Setting<MaybeScopedSetting, YesBool>
}

impl PodcastSettings {
    pub const ALLOWED_KEYS: &[&str] = &[
        "podcast.categories",
        "podcast.explicit"
    ];

    pub fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.categories.collect_errors(errors, source_path);
        self.explicit.collect_errors(errors, source_path);
    }

    pub fn count_errors(&self, count: &mut usize) {
        self.categories.count_errors(count);
        self.explicit.count_errors(count);
    }

    pub fn emit(
        &self,
        emitter: &mut Emitter
    ) {
        self.categories.emit(emitter);
        self.explicit.emit(emitter);
    }

    pub fn from_manifest(
        &mut self,
        element: &Element,
        explicit_scope: bool,
        key: &str
    ) -> Result<(), UnrecognizedOptionError> {
        match key {
            "podcast.categories" => self.categories.from_manifest(element, explicit_scope),
            "podcast.explicit" => self.explicit.from_manifest(element, explicit_scope),
            _ => {
                let error = UnrecognizedOptionError::bad_key(PodcastSettings::ALLOWED_KEYS);
                return Err(error);
            }
        }

        Ok(())
    }

    pub fn new(scope: Scope) -> PodcastSettings {
        PodcastSettings {
            categories: Setting::new("podcast.categories", scope),
            explicit: Setting::new("podcast.explicit", scope)
        }
    }
}
