// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{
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
    SiteUrl,
    Visibility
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

    /// Whether there is anything that is featured and we hence need to render
    /// the browser
    pub fn browser_required(&self) -> bool {
        self.artists.iter().any(|artist| artist.featured()) ||
        self.catalogs.iter().any(|catalog| catalog.featured()) ||
        self.releases
            .iter()
            .any(|release| {
                match release {
                    ProcRelease::Multitrack(multitrack) => multitrack.featured(),
                    ProcRelease::Track(track) => track.featured()
                }
            })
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
    /// rules implemented in this function. As the homepage implicitly
    /// provides the global site title in the case of none having been
    /// explicitly specified, this function also returns the homepage title
    /// for further processing, once established (and if available).
    pub fn ensure_homepage(
        artists: &mut Vec<ProcArtist>,
        catalogs: &mut Vec<ProcCatalog>,
        forced_site_title: String,
        releases: &mut Vec<ProcRelease>,
    ) -> String {
        // 1. If the homepage has already been explicitly set by the user, we
        // return immediately

        for artist in artists.iter() {
            if artist.homepage {
                return artist.name.clone();
            }
        }

        for catalog in catalogs.iter() {
            if catalog.homepage {
                return catalog.title.clone();
            }
        }

        for release in releases.iter() {
            match release {
                ProcRelease::Multitrack(multitrack) => {
                    if multitrack.homepage {
                        return multitrack.title.clone();
                    }

                    for track in &multitrack.tracks {
                        if track.homepage {
                            return track.title.clone();
                        }
                    }
                }
                ProcRelease::Track(track) => {
                    if track.homepage {
                        return track.title.clone();
                    }
                }
            }
        }

        // 2. If there is exactly one public catalog that does not point to an
        // external page, its page becomes the homepage

        let no_public_catalogs = {
            let mut public_catalogs = catalogs
                .iter_mut()
                .filter(|catalog| catalog.public())
                .collect::<Vec<_>>();

            if public_catalogs.len() == 1 {
                let only_public_catalog = &mut public_catalogs[0];

                if only_public_catalog.external_page.is_none() {
                    only_public_catalog.homepage = true;
                    return only_public_catalog.title.clone();
                }
            }

            public_catalogs.is_empty()
        };

        // 3. If there is no public catalog and exactly one public release
        // that does not point to an external page, its page becomes the
        // homepage

        if no_public_catalogs {
            let mut public_releases = releases
                .iter_mut()
                .filter(|release| release.public())
                .collect::<Vec<_>>();

            if public_releases.len() == 1 {
                match &mut public_releases[0] {
                    ProcRelease::Multitrack(multitrack) => {
                        if multitrack.external_page.is_none() {
                            multitrack.homepage = true;
                            return multitrack.title.clone();
                        }
                    }
                    ProcRelease::Track(track) => {
                        if track.external_page.is_none() {
                            track.homepage = true;
                            return track.title.clone();
                        }
                    }
                }
            }
        }

        // 4. If there is no public catalog, only a single public artist that
        // does not point to an external page, and multiple public releases
        // by only that artist, its page becomes the homepage

        if no_public_catalogs {
            let mut public_artists = artists
                .iter_mut()
                .filter(|artist| artist.public())
                .collect::<Vec<_>>();

            if public_artists.len() == 1 {
                let only_public_artist = &mut public_artists[0];

                if only_public_artist.external_page.is_none() &&
                    releases.iter().all(|release| {
                        match release {
                            ProcRelease::Multitrack(multitrack) => {
                                multitrack.public() &&
                                multitrack.artists.contains(&only_public_artist.name)
                            }
                            ProcRelease::Track(track) => {
                                track.public() &&
                                track.artists.contains(&only_public_artist.name)
                            }
                        }
                    })
                {
                    only_public_artist.homepage = true;
                    return only_public_artist.name.clone();
                }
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

            if !catalogs.is_empty() {
                for catalog in catalogs.iter() {
                    register_theme_appearance(&catalog.theme);
                }
            } else {
                for artist in artists.iter() {
                    register_theme_appearance(&artist.theme);
                }

                for release in releases.iter() {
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

        // For an auto-generated catalog homepage we pick up the site title as
        // catalog title as well
        let title = forced_site_title.clone();

        // TODO: We could make an effort to obtain more available user
        // defaults, e.g. reaching back to [ProcSite] to see if anything
        // points to the user wanting to have copy_links (or something else)
        // enabled/disabled, or looking at the existing objects
        // (artists, releases, catalogs) to mirror their default settings as
        // best as possible (they might contradict each other of course so we
        // would need to make assumptions based on frequency of use etc.)
        let catalog = ProcCatalog {
            copy_link: false,
            external_page: None,
            feed_image: None,
            feeds: Feeds::default().into(),
            homepage: true,
            image: None,
            links: Vec::new(),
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
            title,
            updated: None,
            visibility: Visibility::Featured
        };

        catalogs.push(catalog);

        return forced_site_title;
    }

    pub fn featured_artists_in_alphabetical_order(&self) -> Vec<&ProcArtist> {
        let mut featured_artists = self.artists
            .iter()
            .filter(|artist| artist.featured())
            .collect::<Vec<_>>();

        featured_artists.sort_by(|a, b| {
            // TODO: Use proper icu/unicode-based collation, (or for instance
            // the `caseless` crate).
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
        });

        featured_artists
    }

    pub fn featured_catalogs_in_alphabetical_order(&self) -> Vec<&ProcCatalog> {
        let mut featured_catalogs = self.catalogs
            .iter()
            .filter(|catalog| catalog.featured())
            .collect::<Vec<_>>();

        featured_catalogs.sort_by(|a, b| {
            // TODO: Use proper icu/unicode-based collation, (or for instance
            // the `caseless` crate).
            a.title.to_lowercase().cmp(&b.title.to_lowercase())
        });

        featured_catalogs
    }

    pub fn featured_releases_in_release_order(&self) -> Vec<&ProcRelease> {
        let mut featured_releases = self.releases
            .iter()
            .filter(|release| release.featured())
            .collect::<Vec<_>>();

        featured_releases.sort_by(|a, b| ProcRelease::cmp_released_desc_then_title_asc(a, b));

        featured_releases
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
                    if multitrack.public() &&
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
                    if track.public() &&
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

        public_releases.sort_by(|a, b| ProcRelease::cmp_released_desc_then_title_asc(a, b));

        public_releases
    }

    /// At this point "release order" is statically defined as:
    /// - First all releases with release date, going from most recent to oldest
    /// - Then all remaining releases sorted alphabetically ascending by title
    pub fn public_releases_in_release_order<'a>(
        &'a self
    ) -> Vec<&'a ProcRelease> {
        let mut public_releases = Vec::new();

        for release in &self.releases {
            match release {
                ProcRelease::Multitrack(multitrack) => {
                    if multitrack.public() {
                        public_releases.push(release);
                    }
                }
                ProcRelease::Track(track) => {
                    if track.public() {
                        public_releases.push(release);
                    }
                }
            }
        }

        public_releases.sort_by(|a, b| ProcRelease::cmp_released_desc_then_title_asc(a, b));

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
                    if multitrack.public() {
                        for track in &multitrack.tracks {
                            if track.public() {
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
                    if track.public() {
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
                    if multitrack.public() {
                        let is_multitrack_artist = multitrack.artists
                            .iter()
                            .any(|multitrack_artist| *multitrack_artist == artist);

                        for track in &multitrack.tracks {
                            if track.public() &&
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
                    if track.public() &&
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
