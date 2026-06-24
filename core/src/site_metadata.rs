// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use crate::{
    Error,
    SiteCheck,
    SourceHash,
    SourcePath
};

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
    // At parse-time we store references to assets (like "{{custom.css}}") as
    // reference tokens that indicate the filename that needs to be looked up
    // later.
    FileReference(String),
    Markup(String)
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
    /// Checks if all referenced filenames in the site metadata can be
    /// resolved, collects errors for all failures.
    pub fn check_filename_references(
        &self,
        assets: &[SiteAsset],
        site_check: &mut SiteCheck
    ) {
        for token in &self.tokens {
            if let SiteMetadataToken::FileReference(filename) = token {
                if !assets
                    .iter()
                    .any(|site_asset| site_asset.filename == *filename)
                {
                    let error = format!(r#"The file "{filename}" as referenced in site.metadata could not be found among the files declared in site.assets."#);
                    let error = Error::with_source_path(
                        SourcePath::root_path(),
                        error
                    );

                    site_check.error(error);
                }
            }
        }
    }

    /// Parses an input like e.g. "<link href="{{custom.css}}" rel="stylesheet">"
    /// into a sequence of tokens like e.g. ...
    ///
    /// - SiteMetadataToken::Markup("<link href=""),
    /// - SiteMetadataToken::FileReference("custom.css")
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

            tokens.push(SiteMetadataToken::FileReference(filename.to_string()));

            if !trailing_markup.is_empty() {
                tokens.push(SiteMetadataToken::Markup(trailing_markup.to_string()));
            }
        }

        Ok(SiteMetadata { tokens })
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
            SiteMetadataToken::FileReference(filename) => format!("{{{{{filename}}}}}")
        }
    }
}
