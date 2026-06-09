// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use enolib::Element;

use crate::{
    DefaultChain,
    Emitter,
    Error,
    Origin,
    PodcastCategory,
    Scope,
    ScopedSetting,
    Setting,
    SourcePath,
    UnrecognizedOptionError,
    YesBool
};

#[derive(Clone, Debug)]
pub struct PodcastDefaultChains {
    pub categories: DefaultChain<Vec<PodcastCategory>>,
    pub explicit: DefaultChain<YesBool>
}

#[derive(Clone, Debug)]
pub struct PodcastDefaults {
    pub categories: Setting<ScopedSetting, Vec<PodcastCategory>>,
    pub explicit: Setting<ScopedSetting, YesBool>
}

impl PodcastDefaultChains {
    pub fn merge(
        &self,
        defaults: &PodcastDefaults,
        origin: &Origin
    ) -> PodcastDefaultChains {
        PodcastDefaultChains {
            categories: self.categories.merge(&defaults.categories, origin),
            explicit: self.explicit.merge(&defaults.explicit, origin)
        }
    }

    pub fn new() -> PodcastDefaultChains {
        PodcastDefaultChains {
            categories: DefaultChain::new(),
            explicit: DefaultChain::new()
        }
    }

    pub fn push_defaults(
        &mut self,
        defaults: &PodcastDefaults,
        origin: &Origin
    ) {
        self.categories.push(&defaults.categories, origin);
        self.explicit.push(&defaults.explicit, origin);
    }
}

impl PodcastDefaults {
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

    pub fn emit(&self, emitter: &mut Emitter) {
        self.categories.emit(emitter);
        self.explicit.emit(emitter);
    }

    pub fn from_manifest(
        &mut self,
        element: &Element,
        key: &str
    ) -> Result<(), UnrecognizedOptionError> {
        match key {
            "podcast.categories" => self.categories.from_manifest(element),
            "podcast.explicit" => self.explicit.from_manifest(element),
            _ => {
                let error = UnrecognizedOptionError::bad_key(PodcastDefaults::ALLOWED_KEYS);
                return Err(error);
            }
        }

        Ok(())
    }

    pub fn new(scope: Scope) -> PodcastDefaults {
        PodcastDefaults {
            categories: Setting::new("podcast.categories", scope),
            explicit: Setting::new("podcast.explicit", scope)
        }
    }
}
