// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::mem;
use std::path::PathBuf;

use crate::SourceHash;

#[derive(Clone, Debug)]
pub struct SiteAsset {
    pub filename: String,
    pub hash: SourceHash,
    pub path: PathBuf,
    pub user_path: String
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
    pub fn new(path: PathBuf, user_path: String) -> SiteAsset {
        let filename = path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();

        let hash = SourceHash::new(&path);

        SiteAsset {
            filename,
            hash,
            path,
            user_path
        }
    }
}

impl SiteMetadata {
    /// Parses an input like e.g. "<link href="{{custom.css}}" rel="stylesheet">"
    /// into a sequence of tokens like e.g. ...
    ///
    /// - SiteMetadataToken::Markup("<link href=""),
    /// - SiteMetadataToken::UnresolvedSiteAsset("custom.css")
    /// - SiteMetadataToken::Markup("" rel="stylesheet">")
    ///
    /// ... wrapped in a SiteMetadata struct.
    pub fn parse(input: &str) -> Result<SiteMetadata, String> {
        let mut tokens = Vec::new();

        let mut split_on_open = input.split("{{");

        let leading_markup = split_on_open.next().unwrap();

        if leading_markup.contains("}}") {
            return Err(String::from(r#""}}" closing braces not matched by "{{" opening braces"#));
        }

        if !leading_markup.is_empty() {
            tokens.push(SiteMetadataToken::Markup(leading_markup.to_string()));
        }

        while let Some(in_between_open) = split_on_open.next() {
            let mut split_on_close = in_between_open.split("}}");

            let filename = split_on_close.next().unwrap().trim();

            let trailing_markup =  match split_on_close.next() {
                Some(markup) => markup,
                None => return Err(String::from(r#""{{" opening braces not matched by "}}" closing braces"#))
            };

            if split_on_close.next().is_some() {
                return Err(String::from(r#""}}" closing braces not matched by "{{" opening braces"#));
            }

            if filename.is_empty() {
                return Err(String::from(r#"Empty filename between "{{" and "}}" braces"#));
            }

            tokens.push(SiteMetadataToken::UnresolvedSiteAsset(filename.to_string()));

            if !trailing_markup.is_empty() {
                tokens.push(SiteMetadataToken::Markup(trailing_markup.to_string()));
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

    /// This it the reverse of parsing, i.e. the metadata is brought back into
    /// the original text form (supplied by the user) in which it was
    /// parsed.
    pub fn source_text(&self) -> String {
        self.tokens
            .iter()
            .map(|token| token.source_text())
            .collect::<Vec<_>>()
            .join("")
    }
}

impl SiteMetadataToken {
    /// This it the reverse of parsing, i.e. the token is brought back into
    /// the original text form (supplied by the user) in which it was
    /// parsed.
    pub fn source_text(&self) -> String {
        match self {
            SiteMetadataToken::Markup(markup) => markup.clone(),
            // Note that "{{{{{filename}}}}}" can be conceptually divided into
            // "{{ {{ { filename } }} }}", which resolves to "{{example.xyz}}"
            SiteMetadataToken::ResolvedSiteAsset { filename, .. } => format!("{{{{{filename}}}}}"),
            SiteMetadataToken::UnresolvedSiteAsset(filename) => format!("{{{{{filename}}}}}")
        }
    }
}
