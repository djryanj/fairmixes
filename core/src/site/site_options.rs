// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use enolib::RootElement;

use crate::{
    Cache,
    CacheOptimization,
    Context,
    Emitter,
    Error,
    ErrorCollector,
    Flag,
    Favicon,
    MaybeScopedSetting,
    Scope,
    Setting,
    SiteAsset,
    SiteMetadata,
    SiteUrl,
    SourcePath,
    UnrecognizedOptionError
};

#[derive(Clone, Debug)]
pub struct SiteOptions {
    /// Files specified through the site_assets option that are meant to be
    /// included in the build, e.g. to reference/include them from custom
    /// site_metadata.
    pub assets: Setting<MaybeScopedSetting, Vec<SiteAsset>>,
    pub base_url: Setting<MaybeScopedSetting, SiteUrl>,
    pub cache_optimization: Setting<MaybeScopedSetting, CacheOptimization>,
    pub clean_urls: Setting<MaybeScopedSetting, Flag>,
    pub faircamp_signature: Setting<MaybeScopedSetting, Flag>,
    pub favicon: Setting<MaybeScopedSetting, Favicon>,
    pub language: Setting<MaybeScopedSetting, String>,
    /// Arbitrary html content with interpolated filenames like {{example.css}}
    /// specified through the site_metadata option that is injected into the
    /// <head>…</head> section on all rendered pages.
    pub metadata: Setting<MaybeScopedSetting, SiteMetadata>,
    pub title: Setting<MaybeScopedSetting, String>
}

impl SiteOptions {
    pub const ALLOWED_KEYS: &[&str] = &[
        "assets",
        "base_url",
        "cache_optimization",
        "clean_urls",
        "faircamp_signature",
        "favicon",
        "language",
        "metadata",
        "title"
    ];

    pub fn emit(&self, emitter: &mut Emitter) {
        self.assets.emit(emitter);
        self.base_url.emit(emitter);
        self.cache_optimization.emit(emitter);
        self.clean_urls.emit(emitter);
        self.faircamp_signature.emit(emitter);
        self.favicon.emit(emitter);
        self.language.emit(emitter);
        self.metadata.emit(emitter);
        self.title.emit(emitter);
    }

    pub fn new() -> SiteOptions {
        let scope = Scope::Site;

        SiteOptions {
            assets: Setting::new("assets", scope),
            base_url: Setting::new("base_url", scope),
            cache_optimization: Setting::new("cache_optimization", scope),
            clean_urls: Setting::new("clean_urls", scope),
            faircamp_signature: Setting::new("faircamp_signature", scope),
            favicon: Setting::new("favicon", scope),
            language: Setting::new("language", scope),
            metadata: Setting::new("metadata", scope),
            title: Setting::new("title", scope)
        }
    }

    pub fn read(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &dyn RootElement,
        explicit_scope: bool,
        key: &str
    ) -> Result<(), UnrecognizedOptionError> {
        match key {
            "assets" => {
                self.assets.from_manifest_extended(
                    cache,
                    context,
                    dir,
                    element,
                    explicit_scope
                )
            }
            "base_url" => self.base_url.from_manifest(element, explicit_scope),
            "cache_optimization" => self.cache_optimization.from_manifest(element, explicit_scope),
            "clean_urls" => self.clean_urls.from_manifest(element, explicit_scope),
            "faircamp_signature" => self.faircamp_signature.from_manifest(element, explicit_scope),
            "favicon" => {
                self.favicon.from_manifest_extended(
                    cache,
                    context,
                    dir,
                    element,
                    explicit_scope
                )
            }
            "language" => self.language.from_manifest(element, explicit_scope),
            "metadata" => self.metadata.from_manifest(element, explicit_scope),
            "title" => self.title.from_manifest(element, explicit_scope),
            _ => {
                let error = UnrecognizedOptionError::bad_key(SiteOptions::ALLOWED_KEYS);

                return Err(error);
            }
        }

        Ok(())
    }
}

impl ErrorCollector for SiteOptions {
        fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.assets.collect_errors(errors, source_path);
        self.base_url.collect_errors(errors, source_path);
        self.cache_optimization.collect_errors(errors, source_path);
        self.clean_urls.collect_errors(errors, source_path);
        self.faircamp_signature.collect_errors(errors, source_path);
        self.favicon.collect_errors(errors, source_path);
        self.language.collect_errors(errors, source_path);
        self.metadata.collect_errors(errors, source_path);
        self.title.collect_errors(errors, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.assets.count_errors(count);
        self.base_url.count_errors(count);
        self.cache_optimization.count_errors(count);
        self.clean_urls.count_errors(count);
        self.faircamp_signature.count_errors(count);
        self.favicon.count_errors(count);
        self.language.count_errors(count);
        self.metadata.count_errors(count);
        self.title.count_errors(count);
    }
}

