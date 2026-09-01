// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use indoc::formatdoc;
use log::info;
use rayon::prelude::*;

use faircamp_util::ffs;

use crate::{
    Artist,
    Cache,
    CacheOptimization,
    Catalog,
    Context,
    DerivedScope,
    Error,
    FairDir,
    InvalidDir,
    Link,
    Manifest,
    Multitrack,
    Origin,
    PermalinkUsage,
    Processing,
    Reporter,
    Scope,
    SiteAsset,
    SiteGroup,
    SiteMetadata,
    SiteSubdir,
    SiteUrl,
    SourcePath,
    Track,
    TrackGroup,
    UrlSeed,
    ValidDir
};

mod proc_site;
mod site_manifest;
mod site_settings;

pub use proc_site::{
    ProcSite,
    ProcSiteAsset,
    ProcSiteMetadata,
    ProcSiteMetadataToken
};
pub use site_manifest::{
    SiteDefaultChains,
    SiteManifest
};
pub use site_settings::SiteSettings;

const PERMALINK_CONFLICT_RESOLUTION_HINT: &str = "In order to resolve the conflict, explicitly specify non-conflicting permalinks for all involved entities using the permalink setting.";

pub struct ArtistWithGroups<'a> {
    pub artist: &'a Artist,
    pub groups: Vec<&'a SiteGroup>
}

pub struct CatalogWithGroups<'a> {
    pub catalog: &'a Catalog,
    pub groups: Vec<&'a SiteGroup>
}

pub enum GetAny {
    Artist(Arc<Artist>),
    Catalog(Arc<Catalog>),
    InvalidDir(Arc<InvalidDir>),
    Multitrack(Arc<Multitrack>),
    Site(Arc<Site>),
    SiteGroup(Arc<SiteGroup>),
    Track(Arc<Track>),
    TrackGroup(Arc<TrackGroup>),
    ValidDir(Arc<ValidDir>)
}

pub enum ReleaseArc {
    Multitrack(Arc<Multitrack>),
    Track(Arc<Track>)
}

pub enum ReleaseRef<'a> {
    Multitrack(&'a Multitrack),
    Track(&'a Track)
}

pub struct ReleaseWithGroups<'a> {
    pub groups: Vec<&'a SiteGroup>,
    pub release: ReleaseRef<'a>,
}

#[derive(Clone, Debug)]
pub struct Site {
    pub artists: Vec<Arc<Artist>>,
    pub dir_errors: Vec<String>,
    pub dirs: Vec<SiteSubdir>,
    pub manifest: Manifest<SiteManifest>
}

pub struct SiteCheck {
    pub criticals: Vec<String>,
    pub errors: Vec<Error>,
    pub recommendations: Vec<String>,
    pub warnings: Vec<String>
}

pub enum UpdateError {
    FilesystemError(ffs::Error),
    InvalidManifest,
    NotFound
}

impl<'a> ReleaseRef<'a> {
    pub fn title(&self) -> String {
        match self {
            ReleaseRef::Multitrack(multitrack) => multitrack.title(),
            ReleaseRef::Track(track) => track.title()
        }
    }
}

impl Site {
    fn apply_manifest(
        &mut self,
        cache: &Mutex<Cache>,
        content: String,
        context: &Context
    ) {
        if let Ok(document) = self.manifest.read(content) {
            let dir = &context.site_dir;

            for element in document.elements() {
                let scoped_key = element.key();

                let (key, scope) = DerivedScope::extract(scoped_key, Scope::Site);

                let result = match *scope {
                    Scope::Artist => {
                        self.manifest.settings.artist.read(
                            cache,
                            context,
                            dir,
                            element,
                            key
                        )
                    }
                    Scope::Catalog => {
                        self.manifest.settings.catalog.read(
                            cache,
                            context,
                            dir,
                            element,
                            key
                        )
                    }
                    Scope::Multitrack => {
                        self.manifest.settings.multitrack.read(
                            cache,
                            context,
                            dir,
                            element,
                            key
                        )
                    }
                    Scope::Site => {
                        self.manifest.settings.site.read(
                            cache,
                            context,
                            dir,
                            element,
                            scope.explicit,
                            key
                        )
                    }
                    Scope::Track => {
                        self.manifest.settings.track.read(
                            cache,
                            context,
                            dir,
                            element,
                            key
                        )
                    }
                    Scope::Universal => {
                        self.manifest.settings.universal.read(
                            cache,
                            context,
                            dir,
                            element,
                            key
                        )
                    }
                };

                if let Err(error) = result {
                    self.manifest.register_unrecognized(
                        element,
                        error,
                        key,
                        scope
                    );
                }
            }
        }
    }

    pub fn artist_attribution(&self) -> bool {
        self.manifest.settings.site.artist_attribution
            .value()
            .map(|enabled_bool| enabled_bool.into())
            .unwrap_or(true)
    }

    /// Returns all artists on the site
    pub fn artists<'a>(&'a self) -> Vec<&'a Artist> {
        fn recursively_append<'a>(
            artists: &mut Vec<&'a Artist>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(artist) => {
                    artists.push(artist);
                }
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(artists, site_subdir);
                    }
                }
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) |
                SiteSubdir::Multitrack(_) |
                SiteSubdir::Track(_) => ()
            }
        }

        let mut artists = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut artists, site_subdir)
        }

        artists
    }

    /// Returns all artists on the site alongside the groups they're in
    pub fn artists_with_groups_in_alphabetical_order<'a>(
        &'a self
    ) -> Vec<ArtistWithGroups<'a>> {
        fn recursively_append<'a>(
            artists_with_groups: &mut Vec<ArtistWithGroups<'a>>,
            groups: Vec<&'a SiteGroup>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(artist) => {
                    let artist_with_group = ArtistWithGroups {
                        artist,
                        groups
                    };

                    artists_with_groups.push(artist_with_group);
                }
                SiteSubdir::Group(site_group) => {
                    let mut extended_groups = groups.clone();

                    extended_groups.push(site_group);

                    for site_subdir in &site_group.dirs {
                        recursively_append(
                            artists_with_groups,
                            extended_groups.clone(),
                            site_subdir
                        );
                    }
                }
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) |
                SiteSubdir::Multitrack(_) |
                SiteSubdir::Track(_) => ()
            }
        }

        let mut artists_with_groups = Vec::new();

        for site_subdir in &self.dirs {
            let groups = Vec::new();

            recursively_append(
                &mut artists_with_groups,
                groups,
                site_subdir
            );
        }

        artists_with_groups.sort_by(|a, b| {
            // TODO: Use proper icu/unicode-based collation (or for instance
            // the `caseless` crate) for sorting
            a.artist.name().to_lowercase().cmp(&b.artist.name().to_lowercase())
        });

        artists_with_groups
    }

    /// Returns all artists on the site as atomically counted
    /// references (freely movable and cloneable across threads).
    pub fn artists_arc(&self) -> Vec<Arc<Artist>> {
        fn recursively_append(
            artists: &mut Vec<Arc<Artist>>,
            site_subdir: &SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(artist) => {
                    artists.push(Arc::clone(artist));
                }
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(artists, site_subdir);
                    }
                }
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) |
                SiteSubdir::Multitrack(_) |
                SiteSubdir::Track(_) => ()
            }
        }

        let mut artists = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut artists, site_subdir)
        }

        artists
    }

    pub fn assets(&self) -> &[SiteAsset] {
        self.manifest.settings.site.assets
            .value()
            .map(|vec| vec.as_slice())
            .unwrap_or(&[])
    }

    pub fn base_url(&self) -> Option<&SiteUrl> {
        self.manifest.settings.site.base_url.value()
    }

    pub fn cache_optimization(&self) -> CacheOptimization {
        self.manifest.settings.site.cache_optimization
            .value()
            .copied()
            .unwrap_or(CacheOptimization::Default)
    }

    /// Returns all catalogs on the site as atomically counted
    /// references (freely movable and cloneable across threads).
    pub fn catalogs_arc(&self) -> Vec<Arc<Catalog>> {
        fn recursively_append(
            catalogs: &mut Vec<Arc<Catalog>>,
            site_subdir: &SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Catalog(catalog) => {
                    catalogs.push(Arc::clone(catalog));
                }
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(catalogs, site_subdir);
                    }
                }
                SiteSubdir::Artist(_) |
                SiteSubdir::Invalid(_) |
                SiteSubdir::Multitrack(_) |
                SiteSubdir::Track(_) => ()
            }
        }

        let mut catalogs = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut catalogs, site_subdir)
        }

        catalogs
    }

    /// Returns all catalogs with the site groups they're in
    pub fn catalogs_with_groups_in_alphabetical_order<'a>(
        &'a self
    ) -> Vec<CatalogWithGroups<'a>> {
        fn recursively_append<'a>(
            catalogs_with_groups: &mut Vec<CatalogWithGroups<'a>>,
            groups: Vec<&'a SiteGroup>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Invalid(_) |
                SiteSubdir::Multitrack(_) |
                SiteSubdir::Track(_) => (),
                SiteSubdir::Catalog(catalog) => {
                    let catalog_with_group = CatalogWithGroups {
                        catalog,
                        groups
                    };

                    catalogs_with_groups.push(catalog_with_group);
                }
                SiteSubdir::Group(site_group) => {
                    let mut extended_groups = groups.clone();

                    extended_groups.push(site_group);

                    for site_subdir in &site_group.dirs {
                        recursively_append(
                            catalogs_with_groups,
                            extended_groups.clone(),
                            site_subdir
                        );
                    }
                }
            }
        }

        let mut catalogs_with_groups = Vec::new();

        for site_subdir in &self.dirs {
            let groups = Vec::new();

            recursively_append(
                &mut catalogs_with_groups,
                groups,
                site_subdir
            );
        }

        catalogs_with_groups.sort_by(|a, b| {
            // TODO: Use proper icu/unicode-based collation (or for instance
            // the `caseless` crate) for sorting
            a.catalog.title().to_lowercase().cmp(&b.catalog.title().to_lowercase())
        });

        catalogs_with_groups
    }

    /// Performs numerous pre-build checks on the site that result in
    /// recommendations, warnings, non-critical errors, as well as critical
    /// errors that absolutely must be adressed before a build can be
    /// performed
    pub fn check(&self) -> SiteCheck {
        let mut site_check = SiteCheck::new();

        self.check_artist_name_collisions(&mut site_check);
        self.check_homepage_collisions(&mut site_check);
        self.check_image_descriptions(&mut site_check);
        self.check_permalink_collisions_and_omissions(&mut site_check);

        // Directory errors
        for dir_error in &self.dir_errors {
            let error = Error::with_source_path(
                SourcePath::root_path(),
                dir_error.clone()
            );

            site_check.error(error);
        }

        // Manifest errors
        self.manifest.check(
            &mut site_check,
            &SourcePath::root_path().join_file("site.eno")
        );

        // Unresolvable file references in site.metadata
        if let Some(metadata) = &mut self.metadata() {
            metadata.check_filename_references(self.assets(), &mut site_check);
        }

        // Collect errors on entities throughout the entire site tree
        // (those that exist within these entities in isolation)
        for site_subdir in &self.dirs {
            site_subdir.check(&mut site_check)
        }

        // Report on all things that can not be generated in a build due to
        // the public site address not being configured (although the user
        // might expect them to be)
        if self.base_url().is_none() {
            let mut not_generated = Vec::new();

            if self.embeds_requested() {
                not_generated.push("Embeds");
            }

            if self.platform_integration_requested() {
                not_generated.push("Platform integration tag metadata (link previews and/or content embeds)");
            }

            if self.feeds_requested() {
                not_generated.push("Feeds");
            }

            if self.m3u_requested() {
                not_generated.push("M3U playlists");
            }

            if !not_generated.is_empty() {
                let r_not_generated = not_generated.join(", ");
                let message = format!("The public site address has not been configured, therefore the following can not be generated: {r_not_generated}");
                site_check.warning(message);
            }
        }

        site_check
    }

    pub fn clean_urls(&self) -> bool {
        self.manifest.settings.site.clean_urls.is_set()
    }

    /// Checks the names and aliases of all artists in the catalog against
    /// each other, collecting errors for all conflicting pairs
    fn check_artist_name_collisions(
        &self,
        site_check: &mut SiteCheck
    ) {
        let artists = self.artists();
        let mut artists_iter = artists.iter();

        // Iterate all artists
        while let Some(artist_a) = artists_iter.next() {
            // Iterate all artists that follow the already iterated artist
            for artist_b in artists_iter.clone() {
                if artist_a.name() == artist_b.name() {
                    let dir_a = &artist_a.source_path.filesystem_relative();
                    let dir_b = &artist_b.source_path.filesystem_relative();
                    let name = &artist_a.name();

                    let error = formatdoc!("
                        Two artists with the same name exist (which is not supported):

                        A) An artist in directory '{dir_a}' has the name '{name}'
                        B) An artist in directory '{dir_b}' also has the name '{name}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    site_check.critical(error);
                } else if artist_a.aliases_ref()
                    .into_iter()
                    .any(|alias| alias == artist_b.name())
                {
                    let dir_a = &artist_a.source_path.filesystem_relative();
                    let dir_b = &artist_b.source_path.filesystem_relative();
                    let name = &artist_b.name();

                    let error = formatdoc!("
                        An artist with the same name as another artists's alias exists (which is not supported):

                        A) An artist in directory '{dir_b}' has the name '{name}'
                        B) An artist in directory '{dir_a}' has a matching alias '{name}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    site_check.critical(error);
                } else if artist_b.aliases_ref()
                    .into_iter()
                    .any(|alias| alias == artist_a.name())
                {
                    let dir_a_display = &artist_a.source_path.filesystem_relative();
                    let dir_b_display = &artist_b.source_path.filesystem_relative();
                    let name = &artist_a.name();

                    let error = formatdoc!("
                        An artist with the same name as another artists's alias exists (which is not supported):

                        A) An artist in directory '{dir_a_display}' has the name '{name}'
                        B) An artist in directory '{dir_b_display}' has a matching alias '{name}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    site_check.critical(error);
                } else if let Some(alias) = artist_a.aliases_ref()
                    .into_iter()
                    .find(|alias_a|
                        artist_b.aliases_ref()
                            .into_iter()
                            .any(|alias_b| alias_b == *alias_a)
                    )
                {
                    let dir_a = &artist_a.source_path.filesystem_relative();
                    let dir_b = &artist_b.source_path.filesystem_relative();

                    let error = formatdoc!("
                        Two artists with the same alias exist (which is not supported):

                        A) An artist in directory '{dir_a}' has the alias '{alias}'
                        B) An artist in directory '{dir_b}' also has the alias '{alias}'

                        You need to alter (or remove) one of them to resolve this issue.
                    ");

                    site_check.critical(error);
                }
            }
        }
    }

    /// Checks all entities on the site, collecting errors when more than one
    /// is set as the homepage. Also checks for simultaneous use of the
    /// homepage and external_page settings, which is not allowed.
    fn check_homepage_collisions(
        &self,
        site_check: &mut SiteCheck
    ) {
        enum HomepageClaim {
            Artist(Arc<Artist>),
            Catalog(Arc<Catalog>),
            Multitrack(Arc<Multitrack>),
            Track(Arc<Track>)
        }

        let mut claims = Vec::new();

        for artist in &self.artists_arc() {
            if artist.homepage() {
                let claim = HomepageClaim::Artist(Arc::clone(artist));
                claims.push(claim);
            }
        }

        for catalog in &self.catalogs_arc() {
            if catalog.homepage() {
                let claim = HomepageClaim::Catalog(Arc::clone(catalog));
                claims.push(claim);
            }
        }

        for release in &self.releases_arc() {
            match release {
                ReleaseArc::Multitrack(multitrack) => {
                    if multitrack.homepage() {
                        let claim = HomepageClaim::Multitrack(Arc::clone(multitrack));
                        claims.push(claim);
                    }

                    for track in multitrack.tracks_unsorted_arc() {
                        if track.homepage() {
                            let claim = HomepageClaim::Track(Arc::clone(&track));
                            claims.push(claim);
                        }
                    }
                }
                ReleaseArc::Track(track) => {
                    if track.homepage() {
                        let claim = HomepageClaim::Track(Arc::clone(track));
                        claims.push(claim);
                    }
                }
            }
        }

        // Check for simultaneous use of homepage and external_page
        for claim in &claims {
            match claim {
                HomepageClaim::Artist(artist) => {
                    if let Some(external_page) = artist.external_page() {
                        let dir_display = artist.source_path.filesystem_relative();
                        let name = artist.name();

                        let error = format!("The artist {name} in directory {dir_display} points to the external page {external_page} and is simultaneously set to be the homepage. Only one of the two is allowed.");

                        site_check.critical(error);
                    }
                }
                HomepageClaim::Catalog(catalog) => {
                    if let Some(external_page) = catalog.external_page() {
                        let dir_display = catalog.source_path.filesystem_relative();
                        let title = catalog.title();

                        let error = format!("The catalog {title} in directory {dir_display} points to the external page {external_page} and is simultaneously set to be the homepage. Only one of the two is allowed.");

                        site_check.critical(error);
                    }
                }
                HomepageClaim::Multitrack(multitrack) => {
                    if let Some(external_page) = multitrack.external_page() {
                        let dir_display = multitrack.source_path.filesystem_relative();
                        let title = multitrack.title();

                        let error = format!("The multitrack {title} in directory {dir_display} points to the external page {external_page} and is simultaneously set to be the homepage. Only one of the two is allowed.");

                        site_check.critical(error);
                    }
                }
                HomepageClaim::Track(track) => {
                    if let Some(external_page) = track.external_page() {
                        let dir_display = track.source_path.filesystem_relative();
                        let title = track.title();

                        let error = format!("The track {title} in directory {dir_display} points to the external page {external_page} and is simultaneously set to be the homepage. Only one of the two is allowed.");

                        site_check.critical(error);
                    }
                }
            }
        }

        // Check for multiple use of homepage
        if claims.len() > 1 {
            let claims = claims
                .iter()
                .map(|claim| {
                    match claim {
                        HomepageClaim::Artist(artist) => {
                            let dir_display = artist.source_path.filesystem_relative();
                            let name = artist.name();

                            format!("- The artist {name} in directory {dir_display}")
                        }
                        HomepageClaim::Catalog(catalog) => {
                            let dir_display = catalog.source_path.filesystem_relative();
                            let title = catalog.title();

                            format!("- The catalog {title} in directory {dir_display}")
                        }
                        HomepageClaim::Multitrack(multitrack) => {
                            let dir_display = multitrack.source_path.filesystem_relative();
                            let title = multitrack.title();

                            format!("- The multitrack {title} in directory {dir_display}")
                        }
                        HomepageClaim::Track(track) => {
                            let dir_display = track.source_path.filesystem_relative();
                            let title = track.title();

                            format!("- The track {title} in directory {dir_display}")
                        }
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");

            let error = format!("Multiple things are set to be the homepage (but there is only one):\n{claims}");

            site_check.critical(error);
        }
    }

    /// For all covers/images without image description a recommendation is
    /// generated that one should be included
    fn check_image_descriptions(&self, site_check: &mut SiteCheck) {
        for artist in self.published_artists() {
            if artist.image().is_some() && artist.image_description().is_none() {
                let name = artist.name();
                let recommendation = format!("The image for the artist {name} has no image description, it is recommended to add one.");
                site_check.recommendation(recommendation);
            }
        }

        for catalog in self.published_catalogs() {
            if catalog.image().is_some() && catalog.image_description().is_none() {
                let title = catalog.title();
                let recommendation = format!("The image for the catalog {title} has no image description, it is recommended to add one.");
                site_check.recommendation(recommendation);
            }
        }

        for release in self.published_releases() {
            match release {
                ReleaseRef::Multitrack(multitrack) => {
                    if multitrack.cover().is_some() && multitrack.cover_description().is_none() {
                        let title = multitrack.title();
                        let recommendation = format!("The cover for the multitrack release {title} has no cover description, it is recommended to add one.");
                        site_check.recommendation(recommendation);
                    }

                    for track in multitrack.published_tracks_unsorted() {
                        if track.cover().is_some() && track.cover_description().is_none() {
                            let title = track.title();
                            let recommendation = format!("The cover for the track {title} has no cover description, it is recommended to add one.");
                            site_check.recommendation(recommendation);
                        }
                    }
                }
                ReleaseRef::Track(track) => {
                    if track.cover().is_some() && track.cover_description().is_none() {
                        let title = track.title();
                        let recommendation = format!("The cover for the track {title} has no cover description, it is recommended to add one.");
                        site_check.recommendation(recommendation);
                    }
                }
            }
        }
    }

    /// Checks the auto-generated and user-assigned permalinks of all entities
    /// on the site, collecting error when any two conflict each other. Also
    /// collects recommendations for replacing auto-generated permalinks –
    /// which are not truly permanent – with user-assigned ones.
    fn check_permalink_collisions_and_omissions(
        &self,
        site_check: &mut SiteCheck
    ) {
        let mut generated_permalinks = (None, None, None, 0);
        let mut used_permalinks: HashMap<String, PermalinkUsage> = HashMap::new();

        let mut add_generated_usage = |usage: &PermalinkUsage| {
            if generated_permalinks.2.is_some() {
                generated_permalinks.3 += 1;
            } else {
                let label = match usage {
                    PermalinkUsage::Artist { artist, .. } => format!("artist '{}'", artist.name()),
                    PermalinkUsage::Catalog { catalog, .. } => format!("catalog '{}'", catalog.title()),
                    PermalinkUsage::Multitrack { multitrack, .. } => format!("multitrack '{}'", multitrack.title()),
                    PermalinkUsage::Track { track, .. } => format!("track '{}'", track.title())
                };

                if generated_permalinks.1.is_some() {
                    generated_permalinks.2 = Some(label);
                } else if generated_permalinks.0.is_some() {
                    generated_permalinks.1 = Some(label);
                } else {
                    generated_permalinks.0 = Some(label);
                }
            }
        };

        for artist in &self.artists_arc() {
            let permalink = artist.permalink();

            if let Some(previous_usage) = used_permalinks.get(&permalink.value) {
                let artist_dir = artist.source_path.filesystem_relative();
                let generated_or_assigned = permalink.generated_or_assigned_str();
                let name = artist.name();
                let previous_usage_formatted = previous_usage.as_string();
                let value = &permalink.value;

                let error = formatdoc!("
                    Two permalinks are in conflict (= two different pages are competing for the same URL):

                    A) The artist '{name}' from directory '{artist_dir}' has the {generated_or_assigned} permalink '{value}'
                    B) {previous_usage_formatted}

                    {PERMALINK_CONFLICT_RESOLUTION_HINT}
                ");

                site_check.critical(error);
            } else {
                let usage = PermalinkUsage::Artist {
                    artist: Arc::clone(artist),
                    permalink: permalink.clone()
                };

                if permalink.generated {
                    add_generated_usage(&usage);
                }

                used_permalinks.insert(permalink.value, usage);
            }
        }

        for catalog in &self.catalogs_arc() {
            let permalink = catalog.permalink();

            if let Some(previous_usage) = used_permalinks.get(&permalink.value) {
                let catalog_dir = catalog.source_path.filesystem_relative();
                let generated_or_assigned = permalink.generated_or_assigned_str();
                let title = catalog.title();
                let previous_usage_formatted = previous_usage.as_string();
                let value = &permalink.value;

                let error = formatdoc!("
                    Two permalinks are in conflict (= two different pages are competing for the same URL):

                    A) The catalog '{title}' from directory '{catalog_dir}' has the {generated_or_assigned} permalink '{value}'
                    B) {previous_usage_formatted}

                    {PERMALINK_CONFLICT_RESOLUTION_HINT}
                ");

                site_check.critical(error);
            } else {
                let usage = PermalinkUsage::Catalog {
                    catalog: Arc::clone(catalog),
                    permalink: permalink.clone()
                };

                if permalink.generated {
                    add_generated_usage(&usage);
                }

                used_permalinks.insert(permalink.value, usage);
            }
        }

        for release in &self.releases_arc() {
            match release {
                ReleaseArc::Multitrack(multitrack) => {
                    let permalink = multitrack.permalink();

                    if let Some(previous_usage) = used_permalinks.get(&permalink.value) {
                        let generated_or_assigned = permalink.generated_or_assigned_str();
                        let title = multitrack.title();
                        let previous_usage_formatted = previous_usage.as_string();
                        let multitrack_dir = multitrack.source_path.filesystem_relative();
                        let value = &permalink.value;

                        let error = formatdoc!("
                            Two permalinks are in conflict (= two different pages are competing for the same URL):

                            A) The multitrack release '{title}' from directory '{multitrack_dir}' has the {generated_or_assigned} permalink '{value}'
                            B) {previous_usage_formatted}

                            {PERMALINK_CONFLICT_RESOLUTION_HINT}
                        ");

                        site_check.critical(error);
                    } else {
                        let usage = PermalinkUsage::Multitrack {
                            multitrack: Arc::clone(multitrack),
                            permalink: permalink.clone()
                        };

                        if permalink.generated {
                            add_generated_usage(&usage);
                        }

                        used_permalinks.insert(permalink.value, usage);
                    }

                    for track in multitrack.tracks_unsorted_arc() {
                        let permalink = track.permalink(Some(multitrack));

                        if let Some(previous_usage) = used_permalinks.get(&permalink.value) {
                            let generated_or_assigned = permalink.generated_or_assigned_str();
                            let title = track.title();
                            let previous_usage_formatted = previous_usage.as_string();
                            let track_path = track.source_path.filesystem_relative();
                            let value = &permalink.value;

                            let error = formatdoc!("
                                Two permalinks are in conflict (= two different pages are competing for the same URL):

                                A) The track '{title}' from path '{track_path}' has the {generated_or_assigned} permalink '{value}'
                                B) {previous_usage_formatted}

                                {PERMALINK_CONFLICT_RESOLUTION_HINT}
                            ");

                            site_check.critical(error);
                        } else {
                            let usage = PermalinkUsage::Track {
                                permalink: permalink.clone(),
                                track: Arc::clone(&track)
                            };

                            if permalink.generated {
                                add_generated_usage(&usage);
                            }

                            used_permalinks.insert(permalink.value, usage);
                        }
                    }
                }
                ReleaseArc::Track(track) => {
                    let permalink = track.permalink(None);

                    if let Some(previous_usage) = used_permalinks.get(&permalink.value) {
                        let generated_or_assigned = permalink.generated_or_assigned_str();
                        let title = track.title();
                        let previous_usage_formatted = previous_usage.as_string();
                        let track_path = track.source_path.filesystem_relative();
                        let value = &permalink.value;

                        let error = formatdoc!("
                            Two permalinks are in conflict (= two different pages are competing for the same URL):

                            A) The track '{title}' from path '{track_path}' has the {generated_or_assigned} permalink '{value}'
                            B) {previous_usage_formatted}

                            {PERMALINK_CONFLICT_RESOLUTION_HINT}
                        ");

                        site_check.critical(error);
                    } else {
                        let usage = PermalinkUsage::Track {
                            permalink: permalink.clone(),
                            track: Arc::clone(track)
                        };

                        if permalink.generated {
                            add_generated_usage(&usage);
                        }

                        used_permalinks.insert(permalink.value, usage);
                    }
                }
            }
        }

        match generated_permalinks {
            (None, None, None, 0) => (),
            (Some(first), None, None, 0) => {
                let recommendation = format!("The {first} has no user-assigned permalink, it is recommended to assign one.");
                site_check.recommendation(recommendation);
            }
            (Some(first), Some(second), None, 0) => {
                let recommendation = format!("The {first} and the {second} have no user-assigned permalinks, it is recommended to assign some.");
                site_check.recommendation(recommendation);
            }
            (Some(first), Some(second), Some(third), 0) => {
                let recommendation = format!("The {first}, the {second} and the {third} have no user-assigned permalinks, it is recommended to assign some.");
                site_check.recommendation(recommendation);
            }
            (Some(first), Some(second), Some(third), further) => {
                let recommendation = format!("The {first}, the {second}, the {third} and {further} other things have no user-assigned permalinks, it is recommended to assign some.");
                site_check.recommendation(recommendation);
            }
            _ => unreachable!()
        }
    }

    pub fn dealias_artists(&self, artists: &[String]) -> Vec<String> {
        let mut artists_dealiased = Vec::new();

        for artist in artists {
            let mut replace = false;

            for site_artist in self.artists() {
                for false_alias in site_artist.false_aliases_ref() {
                    if artist == false_alias {
                        artists_dealiased.push(site_artist.name().to_string());
                        replace = true;
                    }
                }
            }

            if !replace {
                artists_dealiased.push(artist.to_string());
            }
        }

        return artists_dealiased;
    }

    /// Whether at least one embed was requested to be generated somewhere
    pub fn embeds_requested(&self) -> bool {
        fn recursive_check(site_subdir: &SiteSubdir) -> bool {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) => false,
                SiteSubdir::Group(site_group) => {
                    site_group.dirs
                        .iter()
                        .any(|site_subdir| recursive_check(site_subdir))
                }
                SiteSubdir::Multitrack(multitrack) => {
                    multitrack.online() && multitrack.embeds_requested()
                }
                SiteSubdir::Track(track) => {
                    track.online() && track.embedding()
                }
            }
        }

        self.dirs
            .iter()
            .any(|site_subdir| recursive_check(site_subdir))
    }

    pub fn faircamp_signature(&self) -> bool {
        !self.manifest.settings.site.disable_faircamp_signature.is_set()
    }

    pub fn favicon(&self) -> bool {
        !self.manifest.settings.site.disable_favicon.is_set()
    }

    /// Whether at least one feed was requested to be generated somewhere
    pub fn feeds_requested(&self) -> bool {
        fn recursive_check(site_subdir: &SiteSubdir) -> bool {
            match site_subdir {
                SiteSubdir::Artist(artist) => {
                    artist.online() && artist.feeds().any_requested()
                }
                SiteSubdir::Catalog(catalog) => {
                    catalog.online() && catalog.feeds().any_requested()
                }
                SiteSubdir::Group(site_group) => {
                    site_group.dirs
                        .iter()
                        .any(|site_subdir| recursive_check(site_subdir))
                }
                SiteSubdir::Invalid(_) => false,
                SiteSubdir::Multitrack(multitrack) => {
                    multitrack.online() && multitrack.feeds().any_requested()
                }
                SiteSubdir::Track(_) => false
            }
        }

        self.dirs
            .iter()
            .any(|site_subdir| recursive_check(site_subdir))
    }

    /// The title as defined explicitly by the user, or as a fallback the name
    /// of the site directory, or otherwise just "Faircamp" as a last resort
    pub fn forced_title(&self, context: &Context) -> String {
        // Preferably utilize an explicitly user-set title
        if let Some(site_title) = &self.manifest.settings.site.title.value() {
            return site_title.to_string()
        }

        // If nothing else is available, use the site directory name as
        // title, or if even that is missing somewhow, fall back
        // to "Faircamp"
        match context.site_dir.file_name() {
            Some(site_dir_name) => site_dir_name.to_string_lossy().to_string(),
            None => String::from("Faircamp")
        }
    }

    pub fn get_any(&self, source_path: &SourcePath) -> Option<GetAny> {
        self.dirs
            .iter()
            .find_map(|site_subdir| site_subdir.get_any(source_path))
    }

    pub fn language(&self) -> String {
        self.manifest.settings.site.language
            .value()
            .cloned()
            .unwrap_or_else(|| String::from("en"))
    }

    pub fn links(&self) -> &[Link] {
        self.manifest.settings.site.links
            .value()
            .map(|vec| vec.as_slice())
            .unwrap_or(&[])
    }

    pub fn local_error_count(&self) -> usize {
        let mut count = 0;
        count += self.dir_errors.len();
        self.manifest.count_errors(&mut count);
        count
    }

    /// Whether at least one m3u playlist was requested to be generated somewhere
    pub fn m3u_requested(&self) -> bool {
        fn recursive_check(site_subdir: &SiteSubdir) -> bool {
            match site_subdir {
                SiteSubdir::Artist(artist) => {
                    artist.online() && artist.m3u()
                }
                SiteSubdir::Catalog(catalog) => {
                    catalog.online() && catalog.m3u()
                }
                SiteSubdir::Group(site_group) => {
                    site_group.dirs
                        .iter()
                        .any(|site_subdir| recursive_check(site_subdir))
                }
                SiteSubdir::Invalid(_) => false,
                SiteSubdir::Multitrack(multitrack) => {
                    multitrack.online() && multitrack.m3u()
                }
                SiteSubdir::Track(_) => false
            }
        }

        self.dirs
            .iter()
            .any(|site_subdir| recursive_check(site_subdir))
    }

    pub fn manifest_path(&self, context: &Context) -> PathBuf {
        context.site_dir.join("site.eno")
    }

    pub fn metadata(&self) -> Option<&SiteMetadata> {
        self.manifest.settings.site.metadata.value()
    }

    pub fn new() -> Site {
        let manifest = Manifest::new(SiteManifest::new());

        Site {
            artists: Vec::new(),
            dir_errors: Vec::new(),
            dirs: Vec::new(),
            manifest
        }
    }

    pub fn outgoing_default_chains(&self) -> SiteDefaultChains {
        let settings = &self.manifest.settings;

        let origin = Origin::Site;

        let mut site_default_chains = SiteDefaultChains::new();

        // Order is crucial here: Universal defaults form the base, but they
        // are superseded by specific defaults (artist, catalog, etc.)

        site_default_chains.push_universal_defaults(&settings.universal, &origin);

        site_default_chains.artist.push_artist_defaults(&settings.artist, &origin);
        site_default_chains.catalog.push_catalog_defaults(&settings.catalog, &origin);
        site_default_chains.multitrack.push_multitrack_defaults(&settings.multitrack, &origin);
        site_default_chains.track.push_track_defaults(&settings.track, &origin);

        site_default_chains
    }

    /// Whether platform integration was requested somewhere. Offline entities
    /// are not considered in the determination.
    pub fn platform_integration_requested(&self) -> bool {
        fn recursive_check(site_subdir: &SiteSubdir) -> bool {
            match site_subdir {
                SiteSubdir::Artist(artist) => {
                    artist.online() && artist.platform_integration().enabled()
                }
                SiteSubdir::Catalog(catalog) => {
                    catalog.online() && catalog.platform_integration().enabled()
                }
                SiteSubdir::Group(site_group) => {
                    site_group.dirs
                        .iter()
                        .any(|site_subdir| recursive_check(site_subdir))
                }
                SiteSubdir::Invalid(_) => false,
                SiteSubdir::Multitrack(multitrack) => {
                    multitrack.online() && multitrack.platform_integration_requested()
                }
                SiteSubdir::Track(track) => {
                    track.online() && track.platform_integration().enabled()
                }
            }
        }

        self.dirs
            .iter()
            .any(|site_subdir| recursive_check(site_subdir))
    }

    /// Returns all non-offline and non-unlisted multitracks/tracks of
    /// the site as atomically counted references (freely movable and
    /// cloneable across threads).
    pub fn public_releases_arc(&self) -> Vec<ReleaseArc> {
        fn recursively_append(
            releases: &mut Vec<ReleaseArc>,
            site_subdir: &SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) => (),
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(releases, site_subdir);
                    }
                }
                SiteSubdir::Multitrack(multitrack) => {
                    if multitrack.public() {
                        let release = ReleaseArc::Multitrack(Arc::clone(multitrack));
                        releases.push(release);
                    }
                }
                SiteSubdir::Track(track) => {
                    if track.public() {
                        let release = ReleaseArc::Track(Arc::clone(track));
                        releases.push(release);
                    }
                }
            }
        }

        let mut releases = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut releases, site_subdir)
        }

        releases
    }

    /// Returns all non-offline and non-unlisted releases on the site
    pub fn public_releases<'a>(&'a self) -> Vec<ReleaseRef<'a>> {
        fn recursively_append<'a>(
            releases: &mut Vec<ReleaseRef<'a>>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Catalog(_) => (),
                SiteSubdir::Invalid(_) => (),
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(releases, site_subdir);
                    }
                }
                SiteSubdir::Multitrack(multitrack) => {
                    if multitrack.public() {
                        let release = ReleaseRef::Multitrack(&multitrack);
                        releases.push(release);
                    }
                }
                SiteSubdir::Track(track) => {
                    if track.public() {
                        let release = ReleaseRef::Track(&track);
                        releases.push(release);
                    }
                }
            }
        }

        let mut releases = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut releases, site_subdir)
        }

        releases
    }

    /// Returns all non-offline artists on the site
    pub fn published_artists<'a>(&'a self) -> Vec<&'a Artist> {
        fn recursively_append<'a>(
            artists: &mut Vec<&'a Artist>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(artist) => {
                    if artist.online() {
                        artists.push(artist);
                    }
                }
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(artists, site_subdir);
                    }
                }
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) |
                SiteSubdir::Multitrack(_) |
                SiteSubdir::Track(_) => ()
            }
        }

        let mut artists = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut artists, site_subdir)
        }

        artists
    }

    /// Returns all non-offline catalogs on the site
    pub fn published_catalogs<'a>(&'a self) -> Vec<&'a Catalog> {
        fn recursively_append<'a>(
            catalogs: &mut Vec<&'a Catalog>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Invalid(_) |
                SiteSubdir::Multitrack(_) |
                SiteSubdir::Track(_) => (),
                SiteSubdir::Catalog(catalog) => {
                    if catalog.online() {
                        catalogs.push(catalog);
                    }
                }
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(catalogs, site_subdir);
                    }
                }
            }
        }

        let mut catalogs = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut catalogs, site_subdir)
        }

        catalogs
    }

    /// Returns all non-offline releases on the site
    pub fn published_releases<'a>(&'a self) -> Vec<ReleaseRef<'a>> {
        fn recursively_append<'a>(
            releases: &mut Vec<ReleaseRef<'a>>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Catalog(_) => (),
                SiteSubdir::Invalid(_) => (),
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(releases, site_subdir);
                    }
                }
                SiteSubdir::Multitrack(multitrack) => {
                    if multitrack.online() {
                        let release = ReleaseRef::Multitrack(&multitrack);
                        releases.push(release);
                    }
                }
                SiteSubdir::Track(track) => {
                    if track.online() {
                        let release = ReleaseRef::Track(&track);
                        releases.push(release);
                    }
                }
            }
        }

        let mut releases = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut releases, site_subdir)
        }

        releases
    }

    pub fn read<R: Reporter>(
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>
    ) -> Result<Site, ffs::Error> {
        let mut site = Site::new();

        site.read_site_dir(
            cache,
            context,
            processing
        )?;

        Ok(site)
    }

    fn read_site_dir<R: Reporter>(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        processing: &Processing<R>
    ) -> Result<(), ffs::Error> {
        info!("Reading site directory {}", context.site_dir.display());

        let fair_dir = FairDir::read(
            context,
            &context.site_dir.clone(),
            processing
        )?;

        if fair_dir.artist_manifest.is_some() {
            let site_dir_display = context.site_dir.display();
            let message = format!("An artist.eno manifest may not be placed at the root of the site directory, however it was found there (at '{site_dir_display}'). Please move it into its own (artist) directory");
            self.dir_errors.push(message);
        }

        if fair_dir.catalog_manifest.is_some() {
            let site_dir_display = context.site_dir.display();
            let message = format!("A catalog.eno manifest may not be placed at the root of the site directory, however it was found there (at '{site_dir_display}'). Please move it into its own (catalog) directory");
            self.dir_errors.push(message);
        }

        if fair_dir.defaults_manifest.is_some() {
            let site_dir_display = context.site_dir.display();
            let message = format!("A defaults.eno manifest may not be placed at the root of the site directory, however it was found there (at '{site_dir_display}'). Site-wide defaults can be specified in the site.eno manifest. Otherwise, please move it into its own directory");
            self.dir_errors.push(message);
        }

        if fair_dir.multitrack_manifest.is_some() {
            let site_dir_display = context.site_dir.display();
            let message = format!("A multitrack.eno manifest may not be placed at the root of the site directory, however it was found there (at '{site_dir_display}'). Please move it into its own (multitrack) directory");
            self.dir_errors.push(message);
        }

        if fair_dir.track_manifest.is_some() {
            let site_dir_display = context.site_dir.display();
            let message = format!("A track.eno manifest may not be placed at the root of the site directory, however it was found there (at '{site_dir_display}'). Please move it into its own (track) directory");
            self.dir_errors.push(message);
        }

        if let Some(site_manifest) = &fair_dir.site_manifest {
            info!("Reading site manifest {}", site_manifest.display());

            let manifest_content = ffs::read_to_string(site_manifest)?;

            self.apply_manifest(
                cache,
                manifest_content,
                context
            );
        }

        self.dirs = fair_dir.dirs
            .par_iter()
            .map(|dir_path| {
                SiteSubdir::read(
                    cache,
                    context,
                    dir_path,
                    processing,
                    self.outgoing_default_chains()
                )
            })
            .collect::<Result<Vec<SiteSubdir>, ffs::Error>>()?;

        Ok(())
    }

    /// Regenerates the in-memory content (= stored eno markup) of the
    /// manifest, but notably does not write the manifest file to disk.
    pub fn regenerate_manifest_in_memory(&mut self) -> Result<(), UpdateError> {
        if self.manifest.syntax_error.is_some() {
            return Err(UpdateError::InvalidManifest);
        }

        self.manifest.regenerate();

        Ok(())
    }

    /// Returns all releases on the site
    pub fn releases<'a>(&'a self) -> Vec<ReleaseRef<'a>> {
        fn recursively_append<'a>(
            releases: &mut Vec<ReleaseRef<'a>>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) => (),
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(releases, site_subdir);
                    }
                }
                SiteSubdir::Multitrack(multitrack) => {
                    let release = ReleaseRef::Multitrack(&multitrack);
                    releases.push(release);
                }
                SiteSubdir::Track(track) => {
                    let release = ReleaseRef::Track(&track);
                    releases.push(release);
                }
            }
        }

        let mut releases = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut releases, site_subdir)
        }

        releases
    }

    /// Returns all releases on the site alongside their site groups
    pub fn releases_with_groups_in_alphabetical_order<'a>(
        &'a self
    ) -> Vec<ReleaseWithGroups<'a>> {
        fn recursively_append<'a>(
            groups: Vec<&'a SiteGroup>,
            releases_with_groups: &mut Vec<ReleaseWithGroups<'a>>,
            site_subdir: &'a SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) => (),
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(
                            groups.clone(),
                            releases_with_groups,
                            site_subdir
                        );
                    }
                }
                SiteSubdir::Multitrack(multitrack) => {
                    let release = ReleaseRef::Multitrack(&multitrack);
                    let release_with_group = ReleaseWithGroups {
                        groups,
                        release
                    };

                    releases_with_groups.push(release_with_group);
                }
                SiteSubdir::Track(track) => {
                    let release = ReleaseRef::Track(&track);
                    let release_with_group = ReleaseWithGroups {
                        groups,
                        release
                    };

                    releases_with_groups.push(release_with_group);
                }
            }
        }

        let mut releases_with_groups = Vec::new();

        for site_subdir in &self.dirs {
            let groups = Vec::new();

            recursively_append(
                groups,
                &mut releases_with_groups,
                site_subdir
            );
        }

        releases_with_groups.sort_by(|a, b| {
            // TODO: Use proper icu/unicode-based collation (or for instance
            // the `caseless` crate) for sorting
            a.release.title().to_lowercase().cmp(&b.release.title().to_lowercase())
        });

        releases_with_groups
    }

    /// Returns all releases on the site as atomically counted references
    /// (freely movable and cloneable across threads)
    pub fn releases_arc(&self) -> Vec<ReleaseArc> {
        fn recursively_append(
            releases: &mut Vec<ReleaseArc>,
            site_subdir: &SiteSubdir
        ) {
            match site_subdir {
                SiteSubdir::Artist(_) |
                SiteSubdir::Catalog(_) |
                SiteSubdir::Invalid(_) => (),
                SiteSubdir::Group(site_group) => {
                    for site_subdir in &site_group.dirs {
                        recursively_append(releases, site_subdir);
                    }
                }
                SiteSubdir::Multitrack(multitrack) => {
                    let release = ReleaseArc::Multitrack(Arc::clone(multitrack));
                    releases.push(release);
                }
                SiteSubdir::Track(track) => {
                    let release = ReleaseArc::Track(Arc::clone(track));
                    releases.push(release);
                }
            }
        }

        let mut releases = Vec::new();

        for site_subdir in &self.dirs {
            recursively_append(&mut releases, site_subdir)
        }

        releases
    }

    /// The title as defined explicitly by the user, if available
    pub fn title(&self) -> Option<&String> {
        self.manifest.settings.site.title.value()
    }

    /// Resets and reloads the manifest from the passed content string in
    /// memory only - this notably does not write the manifest file to disk.
    pub fn update_manifest_in_memory(
        &mut self,
        cache: &Mutex<Cache>,
        content: String,
        context: &Context
    ) {
        self.manifest = Manifest::new(SiteManifest::new());

        self.apply_manifest(
            cache,
            content,
            context
        );
    }

    /// Generates a version of the manifest that replaces the given
    /// unrecognized setting with new content, then reloads the manifest from
    /// it - this notably does not write the manifest file to disk.
    pub fn update_unrecognized_setting(
        &mut self,
        cache: &Mutex<Cache>,
        content: &str,
        context: &Context,
        index: usize
    ) {
        let altered_manifest = self.manifest.generate_with_altered_unrecognized_setting(
            content,
            index
        );

        self.manifest = Manifest::new(SiteManifest::new());

        self.apply_manifest(
            cache,
            altered_manifest,
            context
        );
    }

    pub fn url_seed(&self) -> UrlSeed {
        self.manifest.settings.site.url_seed
            .value()
            .cloned()
            .unwrap_or(UrlSeed::default())
    }

    /// Writes the manifest to disk using the latest loaded (or re-generated)
    /// content of the manifest
    pub fn write_manifest_to_disk(
        &self,
        context: &Context
    ) -> Result<(), ffs::Error> {
        let manifest_path = self.manifest_path(context);

        self.manifest.write_to_disk(&manifest_path)
    }
}

impl SiteCheck {
    pub fn critical(&mut self, critical: String) {
        self.criticals.push(critical);
    }

    pub fn error(&mut self, error: Error) {
        self.errors.push(error);
    }

    pub fn new() -> SiteCheck {
        SiteCheck {
            criticals: Vec::new(),
            errors: Vec::new(),
            recommendations: Vec::new(),
            warnings: Vec::new()
        }
    }

    pub fn recommendation(&mut self, recommendation: String) {
        self.recommendations.push(recommendation);
    }

    pub fn warning(&mut self, warning: String) {
        self.warnings.push(warning);
    }
}

impl From<ffs::Error> for UpdateError {
    fn from(item: ffs::Error) -> UpdateError {
        UpdateError::FilesystemError(item)
    }
}
