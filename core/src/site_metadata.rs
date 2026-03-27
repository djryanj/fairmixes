// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::mem;
use std::path::PathBuf;

use crate::SourceHash;

#[derive(Clone, Debug)]
pub struct SiteAsset {
    pub filename: String,
    pub hash: SourceHash,
    pub path: PathBuf
}

/// Represents site metadata - mostly arbitrary html that is injected into the
/// <head>…</head> of the page, which may contain dynamically interpolatable
/// references to filenames - in a parsed, tokenized form.
#[derive(Clone, Debug)]
pub struct SiteMetadata {
    pub tokens: Vec<SiteMetadataToken>
}

#[derive(Clone, Debug)]
pub enum SiteMetadataToken {
    Markup(String),
    ResolvedSiteAsset {
        filename: String,
        hash: String
    },
    /// At parse-time we store references to assets (like "{{custom.css}}") as
    /// unresolved markers that only indicate the filename that needs to be
    /// looked up later. When we validate all filename references, we replace
    /// UnresolvedSiteAsset tokens with ResolvedSiteAsset tokens, which
    /// contain the actually written filename in the build directory and a
    /// hash based on their content (used for cache invalidation).
    UnresolvedSiteAsset(String)
}

impl SiteAsset {
    pub fn new(path: PathBuf) -> SiteAsset {
        let filename = path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();

        let hash = SourceHash::new(&path);

        SiteAsset {
            filename,
            hash,
            path
        }
    }
}

impl SiteMetadata {
    /// Parses e.g. an input like "<link href="{{custom.css}}" rel="stylesheet">"
    /// into a sequence of tokens like SiteMetadataToken::Markup("<link href=""),
    /// SiteMetadataToken::UnresolvedSiteAsset("custom.css"), SiteMetadataToken::Markup("" rel="stylesheet">") for
    /// later rendering, wrapped in a SiteMetadata struct.
    pub fn parse(input: &str) -> Result<SiteMetadata, String> {
        let mut tokens = Vec::new();

        let mut split_on_open = input.split("{{");

        let leading_markup = split_on_open.next().unwrap();

        if leading_markup.contains("}}") {
            return Err(String::from(r#""}}" not matched by a preceding "{{""#));
        }

        tokens.push(SiteMetadataToken::Markup(leading_markup.to_string()));

        while let Some(in_between_open) = split_on_open.next() {
            let mut split_on_close = in_between_open.split("}}");

            let filename = split_on_close.next().unwrap();
            tokens.push(SiteMetadataToken::UnresolvedSiteAsset(filename.to_string()));

            if let Some(trailing_markup) = split_on_close.next() {
                tokens.push(SiteMetadataToken::Markup(trailing_markup.to_string()));
            }

            if split_on_close.next().is_some() {
                return Err(String::from(r#""}}" not matched by a preceding "{{""#));
            }
        }

        Ok(SiteMetadata { tokens })
    }

    /// Returns Ok(()) if all referenced filenames in the site metadata can be
    /// resolved, otherwise returns an Err(Vec<…>) containing all missing
    /// filenames.
    pub fn resolve_filename_references(&mut self, site_assets: &[SiteAsset]) -> Result<(), Vec<String>> {
        let mut missing_files = Vec::new();

        for token in self.tokens.iter_mut() {
            if let SiteMetadataToken::UnresolvedSiteAsset(filename) = token {
                if let Some(site_asset) = site_assets
                    .iter()
                    .find(|site_asset| site_asset.filename == *filename) {
                    *token = SiteMetadataToken::ResolvedSiteAsset {
                        filename: mem::take(filename),
                        hash: site_asset.hash.as_url_safe_base64(),
                    }
                } else {
                    missing_files.push(filename.to_string());
                }
            }
        }

        match missing_files.is_empty() {
            true => Ok(()),
            false => Err(missing_files)
        }
    }
}

impl SiteMetadataToken {
    /// This it the reverse of parsing, i.e. the token is brought back into
    /// the original text from (supplied by the user) in which it was
    /// parsed. We use this to persist site_metadata back into manifests.
    pub fn source_text(&self) -> String {
        match self {
            SiteMetadataToken::Markup(markup) => markup.clone(),
            SiteMetadataToken::ResolvedSiteAsset { filename, .. } => format!("{{{filename}}}"),
            SiteMetadataToken::UnresolvedSiteAsset(filename) => format!("{{{filename}}}")
        }
    }
}
