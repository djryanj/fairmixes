// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};

use faircamp_core::{
    ProcArtist,
    ProcArtistImage,
    ProcArtistImageAsset,
    ProcBackgroundAsset,
    ProcCatalog,
    ProcCover,
    ProcCoverAsset,
    ProcFeedImage,
    ProcMultitrack,
    ProcSite,
    ProcTrack,
    SiteUrl
};

// General idea re. path construction: A dedicated module that just has all
// the functions/helpers to get/look up the right path for each
// asset/dir/page/etc.(something like "routes/router" conceptually but for
// paths) – Allows grasping the structure of the build_dir from the generator
// perspective in one spot.

/// A prefix typed for artists only. A prefix is either empty ("") or
/// guaranteed to end on a trailing slash (e.g. "../" or "../foo/").
#[derive(Clone, Copy, Debug)]
pub struct ArtistPrefix<'a>(&'a str);

/// A prefix typed for catalogs only. A prefix is either empty ("") or
/// guaranteed to end on a trailing slash (e.g. "../" or "../foo/").
#[derive(Clone, Copy, Debug)]
pub struct CatalogPrefix<'a>(&'a str);

/// Either "" or "index.html", depending on the clean urls setting
#[derive(Clone, Copy, Debug)]
pub struct IndexHtmlSuffix(pub &'static str);

/// Either "/" or "/index.html", depending on the clean urls setting
#[derive(Clone, Copy, Debug)]
pub struct IndexSuffix(pub &'static str);

/// A prefix typed for multitracks only. A prefix is either empty ("") or
/// guaranteed to end on a trailing slash (e.g. "../" or "../foo/").
#[derive(Clone, Copy, Debug)]
pub struct MultitrackPrefix<'a>(&'a str);

/// A prefix is either empty ("") or guaranteed to end on a trailing slash
/// (e.g. "../" or "../foo/").
#[derive(Clone, Copy, Debug)]
pub struct Prefix<'a>(&'a str);

// Can't this use static lifetime as well?
#[derive(Clone, Copy, Debug)]
pub struct RootPrefix<'a>(&'a str);

/// A prefix typed for tracks only. A prefix is either empty ("") or
/// guaranteed to end on a trailing slash (e.g. "../" or "../foo/").
#[derive(Clone, Copy, Debug)]
pub struct TrackPrefix<'a>(&'a str);

/// Returns the target file name of the artist/cover image, without any
/// prefixing (i.e. in the context of the artist/catalog directory)
pub fn artist_image_320_target_filename(artist_image: &ProcArtistImage) -> String {
    let artist_asset = &artist_image.fixed_max_320;
    artist_image_target_filename(artist_asset, &artist_image.content_hash)
}

/// The filename of this asset as we are writing it to the artist
/// directory at build time, e.g. something like "fixed_480x240.jpg"
/// or "fluid_640x240.jpg".
pub fn artist_image_target_filename(asset: &ProcArtistImageAsset, content_hash: &str) -> String {
    let extension = asset.path.extension().unwrap().display();
    let format = &asset.format;
    let height = asset.height;
    let width = asset.width;

    format!("artist_{content_hash}_{format}_{width}x{height}.{extension}")
}

pub fn artist_page_prefix(artist: &ProcArtist) -> String {
    if artist.homepage {
        String::new()
    } else {
        format!("{}/", artist.permalink)
    }
}

pub fn background_image_target_filename(asset: &ProcBackgroundAsset) -> String {
    let content_hash = &asset.content_hash;
    let extension = asset.path.extension().unwrap().display();

    format!("background_{content_hash}.{extension}")
}

pub fn catalog_page_prefix(catalog: &ProcCatalog) -> String {
    if catalog.homepage {
        String::new()
    } else {
        format!("{}/", catalog.permalink)
    }
}

/// Returns the target file name of the cover, without any prefixing (i.e. in
/// the context of the release/track directory)
pub fn cover_image_160_target_filename(cover_image: &ProcCover) -> String {
    let cover_asset = &cover_image.max_160;
    cover_image_target_filename(cover_asset, &cover_image.content_hash)
}

pub fn cover_image_target_filename(asset: &ProcCoverAsset, content_hash: &str) -> String {
    let extension = asset.path.extension().unwrap().display();
    let edge_size = asset.edge_size;

    format!("release_{content_hash}_{edge_size}.{extension}")
}

pub fn feed_image_target_filename(asset: &ProcFeedImage) -> String {
    let content_hash = &asset.content_hash;
    let extension = asset.path.extension().unwrap().display();

    format!("feed_{content_hash}.{extension}")
}

/// The passed path must be without leading slash e.g. "foo/bar.ext"
pub fn file_url(
    base_url: &SiteUrl,
    path: impl AsRef<str>
) -> String {
    base_url.with_trailing_slash.clone() + path.as_ref()
}

/// When we construct site-internal linking urls, we always
/// append an index suffix. For instance we might build this:
/// root_prefix ("../") + permalink ("foo") + index_suffix ("/") = "../foo/"
/// If clean_urls is disabled however, we always append an index_suffix "/index.html",
/// so that above example would result in "../foo/index.html".
pub fn index_suffix(site: &ProcSite) -> IndexSuffix {
    match site.clean_urls {
        true => IndexSuffix("/"),
        false => IndexSuffix("/index.html")
    }
}

pub fn index_html_suffix(site: &ProcSite) -> IndexHtmlSuffix {
    match site.clean_urls {
        true => IndexHtmlSuffix(""),
        false => IndexHtmlSuffix("index.html")
    }
}

/// Return the root url of the site, with index.html conditionally
/// appended based on the catalog.clean_urls setting.
pub fn index_url(
    base_url: &SiteUrl,
    site: &ProcSite
) -> String {
    match site.clean_urls {
        true => base_url.with_trailing_slash.clone(),
        false => base_url.with_trailing_slash.clone() + "index.html"
    }
}

/// The passed path must be without leading and trailing slash
pub fn page_index_url(
    base_url: &SiteUrl,
    path: impl AsRef<str>,
    site: &ProcSite
) -> String {
    match site.clean_urls {
        true => base_url.with_trailing_slash.clone() + path.as_ref() + "/",
        false => base_url.with_trailing_slash.clone() + path.as_ref() + "/index.html"
    }
}

/// Similar to 'page_index_url' but takes a prefix (empty or ending on a
/// slash) to interpolate between base_url and
pub fn page_prefix_index_url(
    base_url: &SiteUrl,
    prefix: Prefix,
    site: &ProcSite
) -> String {
    match site.clean_urls {
        true => base_url.with_trailing_slash.clone() + prefix.0,
        false => base_url.with_trailing_slash.clone() + prefix.0 + "index.html"
    }
}

/// The passed path must be without leading and trailing slash (a trailing
/// slash is automatically appended to form the prefix).
pub fn page_prefix(
    base_url: &SiteUrl,
    path: impl AsRef<str>
) -> String {
    base_url.with_trailing_slash.clone() + path.as_ref() + "/"
}

pub fn multitrack_page_prefix(multitrack: &ProcMultitrack) -> String {
    if multitrack.homepage {
        String::new()
    } else {
        format!("{}/", multitrack.permalink)
    }
}

pub fn track_page_prefix(track: &ProcTrack) -> String {
    if track.homepage {
        String::new()
    } else {
        format!("{}/", track.permalink)
    }
}

impl<'a> ArtistPrefix<'a> {
    pub fn into_prefix(self) -> Prefix<'a> {
        Prefix(self.0)
    }

    pub fn new(prefix: &'a str) -> ArtistPrefix<'a> {
        // In debug builds we check whether our stated guarantees for
        // prefixes (must be empty or end on a trailing slash) are actually
        // upheld whenever a prefix is instantiated. In release builds we
        // skip this.
        #[cfg(debug_assertions)]
        if !prefix.is_empty() && !prefix.ends_with('/') {
            panic!("Invalid attempt to instantiate an ArtistPrefix that is neither empty nor terminated by a trailing slash: {prefix}");
        }

        ArtistPrefix(prefix)
    }
}

impl<'a> Display for ArtistPrefix<'a> {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl<'a> CatalogPrefix<'a> {
    pub fn into_prefix(self) -> Prefix<'a> {
        Prefix(self.0)
    }

    pub fn new(prefix: &'a str) -> CatalogPrefix<'a> {
        // In debug builds we check whether our stated guarantees for
        // prefixes (must be empty or end on a trailing slash) are actually
        // upheld whenever a prefix is instantiated. In release builds we
        // skip this.
        #[cfg(debug_assertions)]
        if !prefix.is_empty() && !prefix.ends_with('/') {
            panic!("Invalid attempt to instantiate a CatalogPrefix that is neither empty nor terminated by a trailing slash: {prefix}");
        }

        CatalogPrefix(prefix)
    }
}

impl<'a> Display for CatalogPrefix<'a> {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl IndexSuffix {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for IndexHtmlSuffix {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl Display for IndexSuffix {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl<'a> MultitrackPrefix<'a> {
    pub fn into_prefix(self) -> Prefix<'a> {
        Prefix(self.0)
    }

    pub fn new(prefix: &'a str) -> MultitrackPrefix<'a> {
        // In debug builds we check whether our stated guarantees for
        // prefixes (must be empty or end on a trailing slash) are actually
        // upheld whenever a prefix is instantiated. In release builds we
        // skip this.
        #[cfg(debug_assertions)]
        if !prefix.is_empty() && !prefix.ends_with('/') {
            panic!("Invalid attempt to instantiate a MultitrackPrefix that is neither empty nor terminated by a trailing slash: {prefix}");
        }

        MultitrackPrefix(prefix)
    }
}

impl<'a> Display for MultitrackPrefix<'a> {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl<'a> Prefix<'a> {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn new(prefix: &'a str) -> Prefix<'a> {
        // In debug builds we check whether our stated guarantees for
        // prefixes (must be empty or end on a trailing slash) are actually
        // upheld whenever a prefix is instantiated. In release builds we
        // skip this.
        #[cfg(debug_assertions)]
        if !prefix.is_empty() && !prefix.ends_with('/') {
            panic!("Invalid attempt to instantiate a Prefix that is neither empty nor terminated by a trailing slash: {prefix}");
        }

        Prefix(prefix)
    }
}

impl<'a> Display for Prefix<'a> {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl<'a> RootPrefix<'a> {
    pub fn new(prefix: &'a str) -> RootPrefix<'a> {
        // In debug builds we check whether our stated guarantees for
        // prefixes (must be empty or end on a trailing slash) are actually
        // upheld whenever a prefix is instantiated. In release builds we
        // skip this.
        #[cfg(debug_assertions)]
        if !prefix.is_empty() && !prefix.ends_with('/') {
            panic!("Invalid attempt to instantiate a RootPrefix that is neither empty nor terminated by a trailing slash: {prefix}");
        }

        RootPrefix(prefix)
    }
}

impl<'a> Display for RootPrefix<'a> {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl<'a> TrackPrefix<'a> {
    pub fn into_prefix(self) -> Prefix<'a> {
        Prefix(self.0)
    }

    pub fn new(prefix: &'a str) -> TrackPrefix<'a> {
        // In debug builds we check whether our stated guarantees for
        // prefixes (must be empty or end on a trailing slash) are actually
        // upheld whenever a prefix is instantiated. In release builds we
        // skip this.
        #[cfg(debug_assertions)]
        if !prefix.is_empty() && !prefix.ends_with('/') {
            panic!("Invalid attempt to instantiate a TrackPrefix that is neither empty nor terminated by a trailing slash: {prefix}");
        }

        TrackPrefix(prefix)
    }
}

impl<'a> Display for TrackPrefix<'a> {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}
