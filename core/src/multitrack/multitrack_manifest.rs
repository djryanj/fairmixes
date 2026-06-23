// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{
    Emit,
    Emitter,
    Error,
    ErrorCollector,
    SourcePath,
    TrackDefaults,
    UniversalSettings
};

use super::MultitrackSettings;

#[derive(Clone, Debug)]
pub struct MultitrackManifest {
    pub multitrack: MultitrackSettings,
    pub track: TrackDefaults,
    pub universal: UniversalSettings
}

impl MultitrackManifest {
    pub fn new() -> MultitrackManifest {
        MultitrackManifest {
            multitrack: MultitrackSettings::new(),
            track: TrackDefaults::new(),
            universal: UniversalSettings::new()
        }
    }
}

impl Emit for MultitrackManifest {
    fn emit(&self, emitter: &mut Emitter) {
        self.multitrack.emit(emitter);
        self.track.emit(emitter);
        self.universal.emit(emitter);
    }
}

impl ErrorCollector for MultitrackManifest {
    fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.multitrack.collect_errors(errors, source_path);
        self.track.collect_errors(errors, source_path);
        self.universal.collect_errors(errors, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.multitrack.count_errors(count);
        self.track.count_errors(count);
        self.universal.count_errors(count);
    }
}
