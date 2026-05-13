// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{
    ArtistDefaultChains,
    ArtistDefaults,
    CatalogDefaultChains,
    CatalogDefaults,
    Emit,
    Emitter,
    Error,
    ErrorCollector,
    Origin,
    MultitrackDefaultChains,
    MultitrackDefaults,
    SourcePath,
    TrackDefaultChains,
    TrackDefaults,
    UniversalSettings
};

#[derive(Clone, Debug)]
pub struct SiteDefaultChains {
    pub artist: ArtistDefaultChains,
    pub catalog: CatalogDefaultChains,
    pub multitrack: MultitrackDefaultChains,
    pub track: TrackDefaultChains
}

#[derive(Clone, Debug)]
pub struct SiteManifest {
    pub artist: ArtistDefaults,
    pub catalog: CatalogDefaults,
    pub multitrack: MultitrackDefaults,
    pub site: SiteSettings,
    pub track: TrackDefaults,
    pub universal: UniversalSettings
}

use super::SiteSettings;

impl SiteDefaultChains {
    pub fn new() -> SiteDefaultChains {
        SiteDefaultChains {
            artist: ArtistDefaultChains::new(),
            catalog: CatalogDefaultChains::new(),
            multitrack: MultitrackDefaultChains::new(),
            track: TrackDefaultChains::new()
        }
    }

    pub fn push_universal_defaults(
        &mut self,
        defaults: &UniversalSettings,
        origin: &Origin
    ) {
        self.artist.push_universal_defaults(defaults, origin);
        self.catalog.push_universal_defaults(defaults, origin);
        self.multitrack.push_universal_defaults(defaults, origin);
        self.track.push_universal_defaults(defaults, origin);
    }
}

impl SiteManifest {
    pub fn new() -> SiteManifest {
        SiteManifest {
            artist: ArtistDefaults::new(),
            catalog: CatalogDefaults::new(),
            multitrack: MultitrackDefaults::new(),
            site: SiteSettings::new(),
            track: TrackDefaults::new(),
            universal: UniversalSettings::new()
        }
    }
}

impl Emit for SiteManifest {
    fn emit(&self, emitter: &mut Emitter) {
        self.artist.emit(emitter);
        self.catalog.emit(emitter);
        self.multitrack.emit(emitter);
        self.site.emit(emitter);
        self.track.emit(emitter);
        self.universal.emit(emitter);
    }
}

impl ErrorCollector for SiteManifest {
    fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.artist.collect_errors(errors, source_path);
        self.catalog.collect_errors(errors, source_path);
        self.multitrack.collect_errors(errors, source_path);
        self.site.collect_errors(errors, source_path);
        self.track.collect_errors(errors, source_path);
        self.universal.collect_errors(errors, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.artist.count_errors(count);
        self.catalog.count_errors(count);
        self.multitrack.count_errors(count);
        self.site.count_errors(count);
        self.track.count_errors(count);
        self.universal.count_errors(count);
    }
}
