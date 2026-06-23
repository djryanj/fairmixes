// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{
    ArtistDefaults,
    CatalogDefaults,
    Emit,
    Emitter,
    ErrorCollector,
    MultitrackDefaults,
    SiteCheck,
    SourcePath,
    TrackDefaults,
    UniversalSettings
};

#[derive(Clone, Debug)]
pub struct SiteGroupManifest {
    pub artist: ArtistDefaults,
    pub catalog: CatalogDefaults,
    pub multitrack: MultitrackDefaults,
    pub track: TrackDefaults,
    pub universal: UniversalSettings
}

impl SiteGroupManifest {
    pub fn new() -> SiteGroupManifest{
        SiteGroupManifest {
            artist: ArtistDefaults::new(),
            catalog: CatalogDefaults::new(),
            multitrack: MultitrackDefaults::new(),
            track: TrackDefaults::new(),
            universal: UniversalSettings::new()
        }
    }
}

impl Emit for SiteGroupManifest {
    fn emit(&self, emitter: &mut Emitter) {
        self.artist.emit(emitter);
        self.catalog.emit(emitter);
        self.multitrack.emit(emitter);
        self.track.emit(emitter);
        self.universal.emit(emitter);
    }
}

impl ErrorCollector for SiteGroupManifest {
    fn check(
        &self,
        site_check: &mut SiteCheck,
        source_path: &SourcePath
    ) {
        self.artist.check(site_check, source_path);
        self.catalog.check(site_check, source_path);
        self.multitrack.check(site_check, source_path);
        self.track.check(site_check, source_path);
        self.universal.check(site_check, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.artist.count_errors(count);
        self.catalog.count_errors(count);
        self.multitrack.count_errors(count);
        self.track.count_errors(count);
        self.universal.count_errors(count);
    }
}
