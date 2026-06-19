// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use enolib::Element;

use crate::{
    Cache,
    CacheOptimization,
    Context,
    Emitter,
    EnabledBool,
    Error,
    ErrorCollector,
    Flag,
    Link,
    MaybeScopedSetting,
    Scope,
    Setting,
    SiteAsset,
    SiteMetadata,
    SiteUrl,
    SourcePath,
    UnrecognizedOptionError,
    UrlSeed
};

#[derive(Clone, Debug)]
pub struct SiteSettings {
    pub artist_attribution: Setting<MaybeScopedSetting, EnabledBool>,
    /// Files specified through the site_assets option that are meant to be
    /// included in the build, e.g. to reference/include them from custom
    /// site_metadata.
    pub assets: Setting<MaybeScopedSetting, Vec<SiteAsset>>,
    pub base_url: Setting<MaybeScopedSetting, SiteUrl>,
    pub cache_optimization: Setting<MaybeScopedSetting, CacheOptimization>,
    pub clean_urls: Setting<MaybeScopedSetting, Flag>,
    pub disable_faircamp_signature: Setting<MaybeScopedSetting, Flag>,
    pub disable_favicon: Setting<MaybeScopedSetting, Flag>,
    pub language: Setting<MaybeScopedSetting, String>,
    pub links: Setting<MaybeScopedSetting, Vec<Link>>,
    /// Arbitrary html content with interpolated filenames like {{example.css}}
    /// specified through the site_metadata option that is injected into the
    /// <head>…</head> section on all rendered pages.
    pub metadata: Setting<MaybeScopedSetting, SiteMetadata>,
    pub title: Setting<MaybeScopedSetting, String>,
    pub url_seed: Setting<MaybeScopedSetting, UrlSeed>
}

impl SiteSettings {
    pub const ALLOWED_KEYS: &[&str] = &[
        "artist_attribution",
        "assets",
        "base_url",
        "cache_optimization",
        "clean_urls",
        "disable_faircamp_signature",
        "disable_favicon",
        "language",
        "links",
        "metadata",
        "title",
        "url_seed"
    ];

    pub fn emit(&self, emitter: &mut Emitter) {
        self.artist_attribution.emit(emitter);
        self.assets.emit(emitter);
        self.base_url.emit(emitter);
        self.cache_optimization.emit(emitter);
        self.clean_urls.emit(emitter);
        self.disable_faircamp_signature.emit(emitter);
        self.disable_favicon.emit(emitter);
        self.language.emit(emitter);
        self.links.emit(emitter);
        self.metadata.emit(emitter);
        self.title.emit(emitter);
        self.url_seed.emit(emitter);
    }

    pub fn new() -> SiteSettings {
        let scope = Scope::Site;

        SiteSettings {
            artist_attribution: Setting::new("artist_attribution", scope),
            assets: Setting::new("assets", scope),
            base_url: Setting::new("base_url", scope),
            cache_optimization: Setting::new("cache_optimization", scope),
            clean_urls: Setting::new("clean_urls", scope),
            disable_faircamp_signature: Setting::new("disable_faircamp_signature", scope),
            disable_favicon: Setting::new("disable_favicon", scope),
            language: Setting::new("language", scope),
            links: Setting::new("links", scope),
            metadata: Setting::new("metadata", scope),
            title: Setting::new("title", scope),
            url_seed: Setting::new("url_seed", scope)
        }
    }

    pub fn read(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &Element,
        explicit_scope: bool,
        key: &str
    ) -> Result<(), UnrecognizedOptionError> {
        match key {
            "artist_attribution" => self.artist_attribution.from_manifest(element, explicit_scope),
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
            "disable_faircamp_signature" => self.disable_faircamp_signature.from_manifest(element, explicit_scope),
            "disable_favicon" => self.disable_favicon.from_manifest(element, explicit_scope),
            "language" => self.language.from_manifest(element, explicit_scope),
            "links" => self.links.from_manifest(element, explicit_scope),
            "metadata" => self.metadata.from_manifest(element, explicit_scope),
            "title" => self.title.from_manifest(element, explicit_scope),
            "url_seed" => self.url_seed.from_manifest(element, explicit_scope),
            _ => {
                let error = UnrecognizedOptionError::bad_key(SiteSettings::ALLOWED_KEYS);

                return Err(error);
            }
        }

        Ok(())
    }
}

impl ErrorCollector for SiteSettings {
        fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.artist_attribution.collect_errors(errors, source_path);
        self.assets.collect_errors(errors, source_path);
        self.base_url.collect_errors(errors, source_path);
        self.cache_optimization.collect_errors(errors, source_path);
        self.clean_urls.collect_errors(errors, source_path);
        self.disable_faircamp_signature.collect_errors(errors, source_path);
        self.disable_favicon.collect_errors(errors, source_path);
        self.language.collect_errors(errors, source_path);
        self.links.collect_errors(errors, source_path);
        self.metadata.collect_errors(errors, source_path);
        self.title.collect_errors(errors, source_path);
        self.url_seed.collect_errors(errors, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.artist_attribution.count_errors(count);
        self.assets.count_errors(count);
        self.base_url.count_errors(count);
        self.cache_optimization.count_errors(count);
        self.clean_urls.count_errors(count);
        self.disable_faircamp_signature.count_errors(count);
        self.disable_favicon.count_errors(count);
        self.language.count_errors(count);
        self.links.count_errors(count);
        self.metadata.count_errors(count);
        self.title.count_errors(count);
        self.url_seed.count_errors(count);
    }
}

