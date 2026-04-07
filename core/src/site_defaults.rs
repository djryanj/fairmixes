// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{
    ArtistDefaultChains,
    ArtistDefaults,
    CatalogDefaultChains,
    CatalogDefaults,
    Error,
    ErrorCollector,
    Origin,
    MultitrackDefaultChains,
    MultitrackDefaults,
    SourcePath,
    TrackDefaultChains,
    TrackDefaults
};

#[derive(Clone, Debug)]
pub struct SiteDefaultChains {
    pub artist: ArtistDefaultChains,
    pub catalog: CatalogDefaultChains,
    pub multitrack: MultitrackDefaultChains,
    pub track: TrackDefaultChains
}

#[derive(Clone, Debug)]
pub struct SiteDefaults {
    pub artist: ArtistDefaults,
    pub catalog: CatalogDefaults,
    pub multitrack: MultitrackDefaults,
    pub track: TrackDefaults
}

impl SiteDefaultChains {
    pub fn merge(
        &self,
        defaults: &SiteDefaults,
        origin: &Origin
    ) -> SiteDefaultChains {
        SiteDefaultChains {
            artist: self.artist.merge(&defaults.artist, origin),
            catalog: self.catalog.merge(&defaults.catalog, origin),
            multitrack: self.multitrack.merge(&defaults.multitrack, origin),
            track: self.track.merge(&defaults.track, origin)
        }
    }
}

impl SiteDefaults {
    pub fn new() -> SiteDefaults {
        SiteDefaults {
            artist: ArtistDefaults::new(),
            catalog: CatalogDefaults::new(),
            multitrack: MultitrackDefaults::new(),
            track: TrackDefaults::new()
        }
    }

    pub fn propagate(&self, origin: &Origin) -> SiteDefaultChains {
        SiteDefaultChains {
            artist: self.artist.propagate(origin),
            catalog: self.catalog.propagate(origin),
            multitrack: self.multitrack.propagate(origin),
            track: self.track.propagate(origin)
        }
    }
}

impl ErrorCollector for SiteDefaults {
    fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.artist.collect_errors(errors, source_path);
        self.catalog.collect_errors(errors, source_path);
        self.multitrack.collect_errors(errors, source_path);
        self.track.collect_errors(errors, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.artist.count_errors(count);
        self.catalog.count_errors(count);
        self.multitrack.count_errors(count);
        self.track.count_errors(count);
    }
}
