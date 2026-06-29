// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{
    Asc,
    DownloadAccessBundle,
    Feeds,
    Link,
    PlatformIntegration,
    ProcArtist,
    ProcCatalog,
    ProcPodcastMeta,
    ProcRelease,
    ProcTheme,
    ProcTrackWithMultitrackContext,
    SiteAsset,
    SiteMetadata,
    SiteMetadataToken,
    SiteUrl
};

/// The preprocessed site (transformed from the original [Site]).
#[derive(Debug, Deserialize, Serialize)]
pub struct ProcSite {
    pub artist_attribution: bool,
    pub artists: Vec<ProcArtist>,
    /// Regardless of how the user supplied it, we are storing the base_url in
    /// a normalized form that ensures a trailing slash is always present
    /// (https://example.com/).
    pub base_url: Option<SiteUrl>,
    pub catalogs: Vec<ProcCatalog>,
    pub clean_urls: bool,
    pub faircamp_signature: bool,
    pub favicon: bool,
    pub language_code: String,
    pub links: Vec<Link>,
    pub releases: Vec<ProcRelease>,
    pub site_assets: Vec<ProcSiteAsset>,
    pub site_metadata: Option<ProcSiteMetadata>,
    pub title: String,
    /// Most asset urls contain a deterministically random (=hashed) path
    /// segment. Out of the box, a static default string is used as a salt
    /// for hashing, which means that initially all urls remain stable
    /// between deployments. Faircamp's configuration allows to either
    /// override the salt manually (thereby keeping urls valid until a
    /// different salt is set), or let it be automatically randomized on each
    /// deployment, thereby invalidating all download asset urls on each
    /// deployment.
    pub url_salt: String
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProcSiteAsset {
    pub content_hash: String,
    pub filename: String,
    pub path: PathBuf
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProcSiteMetadata {
    pub tokens: Vec<ProcSiteMetadataToken>
}

#[derive(Debug, Deserialize, Serialize)]
pub enum ProcSiteMetadataToken {
    Markup(String),
    SiteAsset {
        filename: String,
        hash: String
    }
}

impl ProcSite {
    pub fn adaptive_theme_requested(&self) -> bool {
        self.artists.iter().any(|artist| {
            artist.theme.dark.is_some() && artist.theme.light.is_some()
        }) ||
        self.catalogs.iter().any(|catalog| {
            catalog.theme.dark.is_some() && catalog.theme.light.is_some()
        }) ||
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => {
                        multitrack.theme.dark.is_some() &&
                        multitrack.theme.light.is_some()
                    }
                    ProcRelease::Track(track) => {
                        track.theme.dark.is_some() &&
                        track.theme.light.is_some()
                    }
                }
            })
    }

    /// By using this we signal that in the respective location in the code we
    /// expect base_url to be present (because we made sure of it). Panics if
    /// base_url is not available.
    pub fn base_url_unchecked(&self) -> &SiteUrl {
        self.base_url.as_ref().unwrap()
    }

    /// Whether there is anything that is discoverable and we hence need to render
    /// the browser
    pub fn browser_required(&self) -> bool {
        self.artists.iter().any(|artist| artist.discoverable()) ||
        self.catalogs.iter().any(|catalog| catalog.discoverable()) ||
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => multitrack.discoverable(),
                    ProcRelease::Track(track) => track.discoverable()
                }
            })
    }

    /// All artists on the site that are non-unlisted, discoverable, and have
    /// either a local or external page (which constitutes the reason for
    /// them to even show up in the browse/search navigation).
    pub fn discoverable_artists_in_alphabetical_order(&self) -> Vec<&ProcArtist> {
        let mut discoverable_artists = self.artists
            .iter()
            .filter(|artist| artist.discoverable())
            .collect::<Vec<_>>();

        discoverable_artists.sort_by(|a, b| {
            // TODO: Use proper icu/unicode-based collation, (or for instance
            // the `caseless` crate).
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
        });

        discoverable_artists
    }

    /// All catalogs on the site that are non-unlisted, discoverable, and have
    /// a local page (which constitutes the reason for them to even show up
    /// in the browse/search navigation).
    pub fn discoverable_catalogs_in_alphabetical_order(&self) -> Vec<&ProcCatalog> {
        let mut discoverable_catalogs = self.catalogs
            .iter()
            .filter(|catalog| catalog.discoverable())
            .collect::<Vec<_>>();

        discoverable_catalogs.sort_by(|a, b| {
            // TODO: Use proper icu/unicode-based collation, (or for instance
            // the `caseless` crate).
            a.title.to_lowercase().cmp(&b.title.to_lowercase())
        });

        discoverable_catalogs
    }

    /// All releases on the site that are non-unlisted and discoverable and have
    /// a local page (which constitutes the reason for them to even show up
    /// in the browse/search navigation)
    pub fn discoverable_releases_in_release_order(&self) -> Vec<&ProcRelease> {
        let mut discoverable_releases = self.releases
            .iter()
            .filter(|release| release.discoverable())
            .collect::<Vec<_>>();

        discoverable_releases.sort_by(|a, b| ProcRelease::cmp_released_then_title(a, b, Asc));

        discoverable_releases
    }

    /// Whether at least one embed was requested to be generated somewhere.
    /// This lets us know to generate some css/js used in embeds only, and/or
    /// to print a warning in case the base_url is missing and we hence
    /// couldn't generate any embeds in spite of them being requested.
    pub fn embeds_requested(&self) -> bool {
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => {
                        multitrack.embedding ||
                        multitrack.tracks.iter().any(|track| track.embedding)
                    }
                    ProcRelease::Track(track) => {
                        track.embedding
                    }
                }
            })
    }

    /// If no artist, catalog, multitrack or track page has been explicitly
    /// set as homepage, we automatically choose or add one based on the
    /// rules implemented in this function.
    pub fn ensure_homepage(&mut self) {
        // 1. If the homepage has already been explicitly set by the user, we
        // return immediately
        if self.artists.iter().any(|artist| artist.homepage) ||
            self.catalogs.iter().any(|catalog| catalog.homepage) ||
            self.releases.iter().any(|release| release.homepage())
        {
            return;
        }

        // 2. If there is exactly one catalog, the catalog page becomes the
        // homepage
        if self.catalogs.len() == 1 {
            self.catalogs[0].homepage = true;
            return;
        }

        // 3. If there is no catalog and exactly one release, the release page
        // becomes the homepage
        if self.catalogs.is_empty() && self.releases.len() == 1 {
            match &mut self.releases[0] {
                ProcRelease::Multitrack(multitrack) => {
                    multitrack.homepage = true;
                }
                ProcRelease::Track(track) => {
                    track.homepage = true;
                }
            }

            return;
        }

        // 4. If there is no catalog, only a single artist and multiple releases by only
        // that artist, the artist page becomes the homepage
        if self.catalogs.is_empty() && self.artists.len() == 1 {
            let artist = &mut self.artists[0];

            if self.releases.iter().all(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => {
                        multitrack.artists.contains(&artist.name)
                    }
                    ProcRelease::Track(track) => {
                        track.artists.contains(&artist.name)
                    }
                }
            }) {
                artist.homepage = true;
                return;
            }
        }

        // 5. In any other case we automatically create a simplified catalog
        // page featuring all releases

        // Auto-derive a theme from all available content. Approach: If
        // catalogs exist we use the theme used by most of them. Otherwise we
        // use the theme that is used by most artist and releases, combined.
        let theme = {
            struct ThemeAppearances {
                count: usize,
                stylesheet_filename: String,
                theme: ProcTheme
            }

            let mut theme_appearances: Vec<ThemeAppearances> = Vec::new();

            let mut register_theme_appearance = |theme: &ProcTheme| {
                let stylesheet_filename = theme.stylesheet_filename();

                if let Some(appearances) = &mut theme_appearances
                    .iter_mut()
                    .find(|appearances| appearances.stylesheet_filename == stylesheet_filename)
                {
                    appearances.count += 1;
                } else {
                    let appearances = ThemeAppearances {
                        count: 1,
                        stylesheet_filename,
                        theme: theme.clone()
                    };

                    theme_appearances.push(appearances);
                }
            };

            if !self.catalogs.is_empty() {
                for catalog in &self.catalogs {
                    register_theme_appearance(&catalog.theme);
                }
            } else {
                for artist in &self.artists {
                    register_theme_appearance(&artist.theme);
                }

                for release in &self.releases {
                    register_theme_appearance(release.theme());
                }
            }

            // Sort most often occuring themes to the start of the Vec
            theme_appearances.sort_by(|a, b| b.count.cmp(&a.count));

            theme_appearances
                .drain(..)
                .next()
                .map(|appearances| appearances.theme)
                .unwrap_or(ProcTheme::default())
        };

        // TODO: We could make an effort to obtain more available user
        // defaults, e.g. reaching back to [ProcSite] to see if anything
        // points to the user wanting to have copy_links (or something else)
        // enabled/disabled, or looking at the existing objects
        // (artists, releases, catalogs) to mirror their default settings as
        // best as possible (they might contradict each other of course so we
        // would need to make assumptions based on frequency of use etc.)
        let catalog = ProcCatalog {
            copy_link: false,
            discoverable: false,
            external_page: None,
            feed_image: None,
            feeds: Feeds::default().into(),
            homepage: true,
            image: None,
            links: Vec::new(),
            local_page: true,
            m3u: false,
            more: None,
            more_label: None,
            // TODO: An auto-generated catalog page can not possibly have a
            // meaningful (or in any sense permanent) permalink, so we need
            // to make sure this either isn't used at all, or we introduce
            // the option not to have a permalink just for this (possibly by
            // using some other/new page type than a "Catalog page" for the
            // auto-generated homepage).
            permalink: String::from("homepage"),
            platform_integration: PlatformIntegration::default(),
            podcast: ProcPodcastMeta::default(),
            published: None,
            source_path: String::from(""),
            synopsis: None,
            theme,
            // TODO: Best effort title determination from available site content?
            title: String::from("Faircamp"),
            unlisted: false,
            updated: None
        };

        self.catalogs.push(catalog);
    }

    pub fn feeds_requested(&self) -> bool {
        self.artists.iter().any(|artist| artist.feeds.any_requested()) ||
        self.catalogs.iter().any(|catalog| catalog.feeds.any_requested()) ||
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => {
                        multitrack.feeds.any_requested()
                    }
                    ProcRelease::Track(_) => false
                }
            })
    }

    /// Whether at least one m3u playlist was requested to be generated somewhere.
    pub fn m3u_requested(&self) -> bool {
        self.artists.iter().any(|artist| artist.m3u) ||
        self.catalogs.iter().any(|catalog| catalog.m3u) ||
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => multitrack.m3u,
                    ProcRelease::Track(_) => false
                }
            })
    }

    /// Whether at least one platform integration (= tags for link previews or
    /// content embeds) was requested to be generated somewhere.
    pub fn platform_integration_requested(&self) -> bool {
        self.artists.iter().any(|artist| artist.platform_integration.enabled()) ||
        self.catalogs.iter().any(|catalog| catalog.platform_integration.enabled()) ||
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => multitrack.platform_integration.enabled(),
                    ProcRelease::Track(track) => track.platform_integration.enabled()
                }
            })
    }

    /// All non-unlisted releases that are associated with the artist through
    /// a name or alias. With multitrack releases the artist can be a
    /// multitrack artist or an artist on one of the tracks inside the
    /// multitrack to be associated with the multitrack release.
    pub fn public_releases_for_artist_in_release_order<'a>(
        &'a self,
        artist: &ProcArtist
    ) -> Vec<&'a ProcRelease> {
        let mut public_releases = Vec::new();

        for release in &self.releases {
            match release {
                ProcRelease::Multitrack(multitrack) => {
                    if !multitrack.unlisted &&
                        (
                            multitrack.artists
                                .iter()
                                .any(|multitrack_artist| {
                                    *multitrack_artist == artist.name ||
                                    artist.aliases
                                        .iter()
                                        .any(|alias| multitrack_artist == alias)
                                }) ||
                            multitrack.tracks
                                .iter()
                                .any(|track| {
                                    track.artists
                                        .iter()
                                        .any(|track_artist| {
                                            *track_artist == artist.name ||
                                            artist.aliases
                                                .iter()
                                                .any(|alias| track_artist == alias)
                                        })
                                })
                        )
                    {
                        public_releases.push(release);
                    }
                }
                ProcRelease::Track(track) => {
                    if !track.unlisted &&
                        track.artists
                            .iter()
                            .any(|track_artist| {
                                *track_artist == artist.name ||
                                artist.aliases
                                    .iter()
                                    .any(|alias| track_artist == alias)
                            })
                    {
                        public_releases.push(release);
                    }
                }
            }
        }

        public_releases.sort_by(|a, b| ProcRelease::cmp_released_then_title(a, b, Asc));

        public_releases
    }

    pub fn public_releases_in_release_order<'a>(
        &'a self
    ) -> Vec<&'a ProcRelease> {
        let mut public_releases = Vec::new();

        for release in &self.releases {
            match release {
                ProcRelease::Multitrack(multitrack) => {
                    if !multitrack.unlisted {
                        public_releases.push(release);
                    }
                }
                ProcRelease::Track(track) => {
                    if !track.unlisted {
                        public_releases.push(release);
                    }
                }
            }
        }

        public_releases.sort_by(|a, b| ProcRelease::cmp_released_then_title(a, b, Asc));

        public_releases
    }

    pub fn public_tracks_in_feed_order<'a>(
        &'a self
    ) -> Vec<ProcTrackWithMultitrackContext<'a>> {
        let mut tracks = self.public_tracks_unsorted();
        tracks.sort_by(|a, b| ProcTrackWithMultitrackContext::cmp_feed_criteria(a, b));
        tracks
    }

    /// Returns a flattened list of all non-unlisted tracks on the site, in no
    /// particular order.
    fn public_tracks_unsorted<'a>(
        &'a self
    ) -> Vec<ProcTrackWithMultitrackContext<'a>> {
        let mut tracks = Vec::new();

        for release in &self.releases {
            match release {
                ProcRelease::Multitrack(multitrack) => {
                    if !multitrack.unlisted {
                        for track in &multitrack.tracks {
                            if !track.unlisted {
                                let track_with_multitrack_context = ProcTrackWithMultitrackContext {
                                    multitrack: Some(multitrack),
                                    track
                                };

                                tracks.push(track_with_multitrack_context);
                            }
                        }
                    }
                }
                ProcRelease::Track(track) => {
                    if !track.unlisted {
                        let track_with_multitrack_context = ProcTrackWithMultitrackContext {
                            multitrack: None,
                            track
                        };

                        tracks.push(track_with_multitrack_context);
                    }
                }
            }
        }

        tracks
    }

    pub fn public_tracks_for_artist_in_feed_order<'a>(
        &'a self,
        artist: &str
    ) -> Vec<ProcTrackWithMultitrackContext<'a>> {
        let mut tracks = self.public_tracks_for_artist_unsorted(artist);
        tracks.sort_by(|a, b| ProcTrackWithMultitrackContext::cmp_feed_criteria(a, b));
        tracks
    }

    /// Returns a flattened list of all non-unlisted tracks of the artist on
    /// the site, in no particular order.
    pub fn public_tracks_for_artist_unsorted<'a>(
        &'a self,
        artist: &str
    ) -> Vec<ProcTrackWithMultitrackContext<'a>> {
        let mut tracks = Vec::new();

        for release in &self.releases {
            match release {
                ProcRelease::Multitrack(multitrack) => {
                    if !multitrack.unlisted {
                        let is_multitrack_artist = multitrack.artists
                            .iter()
                            .any(|multitrack_artist| *multitrack_artist == artist);

                        for track in &multitrack.tracks {
                            if !track.unlisted &&
                                (
                                    is_multitrack_artist ||
                                    track.artists
                                        .iter()
                                        .any(|track_artist| *track_artist == artist)
                                )
                            {
                                let track_with_multitrack_context = ProcTrackWithMultitrackContext {
                                    multitrack: Some(multitrack),
                                    track
                                };

                                tracks.push(track_with_multitrack_context);
                            }
                        }
                    }
                }
                ProcRelease::Track(track) => {
                    if !track.unlisted &&
                        track.artists
                            .iter()
                            .any(|track_artist| *track_artist == artist)
                    {
                        let track_with_multitrack_context = ProcTrackWithMultitrackContext {
                            multitrack: None,
                            track
                        };

                        tracks.push(track_with_multitrack_context);
                    }
                }
            }
        }

        tracks
    }

    /// Whether at least one multitrack or track uses unlock codes for
    /// downloads.
    pub fn unlock_requested(&self) -> bool {
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => {
                        matches!(multitrack.download_access, DownloadAccessBundle::Code { .. }) ||
                        multitrack.tracks
                            .iter()
                            .any(|track| {
                                matches!(track.download_access, DownloadAccessBundle::Code { .. })
                            })
                    }
                    ProcRelease::Track(track) => {
                        matches!(track.download_access, DownloadAccessBundle::Code { .. })
                    }
                }
            })
    }
}

impl ProcSiteAsset {
    pub fn from(site_asset: &SiteAsset) -> ProcSiteAsset {
        ProcSiteAsset {
            content_hash: site_asset.hash.as_url_safe_base64(),
            filename: site_asset.filename.clone(),
            path: site_asset.path.clone()
        }
    }
}

impl ProcSiteMetadata {
    pub fn from(
        site_assets: &[SiteAsset],
        site_metadata: &SiteMetadata
    ) -> ProcSiteMetadata {
        let tokens = site_metadata.tokens
            .iter()
            .map(|token| {
                match token {
                    SiteMetadataToken::Markup(markup) => {
                        ProcSiteMetadataToken::Markup(markup.clone())
                    }
                    SiteMetadataToken::FileReference(filename) => {
                        let hash = if let Some(site_asset) = site_assets
                            .iter()
                            .find(|site_asset| site_asset.filename == *filename)
                        {
                            site_asset.hash.as_url_safe_base64()
                        } else {
                            String::new()
                        };

                        ProcSiteMetadataToken::SiteAsset {
                            filename: filename.clone(),
                            hash
                        }
                    }
                }
            })
            .collect::<Vec<ProcSiteMetadataToken>>();

        ProcSiteMetadata {
            tokens
        }
    }
}
