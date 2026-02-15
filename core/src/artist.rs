// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use crate::{
    DescribedImage,
    Feeds,
    IdleSubdir,
    Link,
    PodcastPropagatingIn,
    Propagation,
    PropagatingIn,
    Permalink,
    ThemePropagatingIn
};

#[derive(Debug)]
pub struct Artist {
    /// If an artist is found on a release/track under one of their aliases,
    /// their alias name on that release/track stays unaltered, but the
    /// artist is, and remains, mapped to that release/track throughout.
    pub aliases: Vec<String>,
    pub copy_link: PropagatingIn<bool>,
    pub dir_errors: Vec<String>,
    pub dirs: Vec<IdleSubdir>,
    /// This is only set when an external_page option is specified for an
    /// artist in a manifest. Its presence indicates that we don't generate
    /// an internal (featured) artist page, but instead link to the artist on
    /// an external page.
    pub external_page: Option<String>,
    /// If an artist is found on a release/track under one of their false
    /// aliases, their false alias on that release/track is replaced with
    /// their regular artist name during preprocessing/building (and consequently
    /// the artist is, and remains, mapped to that release/track throughout.
    /// Note that multiple artists can replace a single, shared false alias,
    /// for instance: "Alice feat. Bob" can be a false alias for both Alice and
    /// Bob, turning one false release/track artist ("Alice feat. Bob") into
    /// two ("Alice", "Bob").
    pub false_aliases: Vec<String>,
    /// While reading the catalog we annotate artists who are featured
    /// (i.e. get their own page) with this flag. This helps us to correctly
    /// link to their pages where needed.
    pub featured: bool,
    pub feeds: PropagatingIn<Feeds>,
    pub image: Option<DescribedImage>,
    pub index_page: bool,
    pub internal_page: bool,
    pub links: Vec<Link>,
    /// Whether an m3u playlist should be generated and provided for this artist
    pub m3u: PropagatingIn<bool>,
    pub manifest_errors: Vec<String>,
    pub more: Option<String>,
    /// Optional override label for the button that (by default) says "More" on the
    /// artist page and points to additional long-form content for the artist.
    pub more_label: PropagatingIn<Option<String>>,
    pub name: String,
    pub offline: bool,
    pub permalink: Option<Permalink>,
    pub podcast: PodcastPropagatingIn,
    pub searchable: bool,
    /// Relative path of the artist directory in the catalog directory
    /// (for instance used to augment permalink conflict errors with
    /// additional info for resolving the conflict).
    pub source_dir: PathBuf,
    pub synopsis: Option<String>,
    pub theme: ThemePropagatingIn,
    pub unlisted: bool
}

impl Artist {
    pub fn new(
        name: impl Into<String>,
        propagation: Propagation,
        source_dir: PathBuf
    ) -> Artist {
        let name = name.into();

        Artist {
            aliases: Vec::new(),
            copy_link: propagation.copy_link.into(),
            dir_errors: Vec::new(),
            dirs: Vec::new(),
            external_page: None,
            false_aliases: Vec::new(),
            featured: false,
            feeds: propagation.feeds.into(),
            image: None,
            // TODO: Expose through manifest(s)
            index_page: false,
            // TODO: Expose through manifest(s)
            internal_page: true,
            links: Vec::new(),
            m3u: propagation.m3u.into(),
            manifest_errors: Vec::new(),
            more: None,
            more_label: propagation.more_label.into(),
            name,
            // TODO: Expose through manifest(s)
            offline: false,
            permalink: None,
            podcast: propagation.podcast.into(),
            // TODO: Expose through manifest(s)
            searchable: false,
            source_dir,
            synopsis: None,
            theme: propagation.theme.into(),
            unlisted: false
        }
    }

    /// Returns either the manually specified permalink from the manifest, or
    /// a permalink dynamically generated from the name
    pub fn permalink(&self) -> Permalink {
        match &self.permalink {
            Some(permalink) => permalink.clone(),
            None => {
                Permalink::generate(&self.name)
            }
        }
    }
}
