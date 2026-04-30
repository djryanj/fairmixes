// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use enolib::RootElement;

use crate::{
    Cache,
    Context,
    DefaultChain,
    Emitter,
    EnabledBool,
    Error,
    ErrorCollector,
    Feeds,
    Origin,
    PlatformIntegration,
    PodcastDefaultChains,
    PodcastDefaults,
    Scope,
    ScopedSetting,
    Setting,
    SourcePath,
    ThemeDefaultChains,
    ThemeDefaults,
    UnrecognizedOptionError,
    YesBool
};

#[derive(Clone, Debug)]
pub struct CatalogDefaultChains {
    pub copy_link: DefaultChain<EnabledBool>,
    pub feeds: DefaultChain<Feeds>,
    pub local_page: DefaultChain<YesBool>,
    pub m3u: DefaultChain<EnabledBool>,
    pub more_label: DefaultChain<String>,
    pub platform_integration: DefaultChain<PlatformIntegration>,
    pub podcast: PodcastDefaultChains,
    pub searchable: DefaultChain<YesBool>,
    pub theme: ThemeDefaultChains
}

#[derive(Clone, Debug)]
pub struct CatalogDefaults {
    pub copy_link: Setting<ScopedSetting, EnabledBool>,
    pub feeds: Setting<ScopedSetting, Feeds>,
    pub local_page: Setting<ScopedSetting, YesBool>,
    pub m3u: Setting<ScopedSetting, EnabledBool>,
    pub more_label: Setting<ScopedSetting, String>,
    pub platform_integration: Setting<ScopedSetting, PlatformIntegration>,
    pub podcast: PodcastDefaults,
    pub searchable: Setting<ScopedSetting, YesBool>,
    pub theme: ThemeDefaults
}

impl CatalogDefaultChains {
    pub fn merge(
        &self,
        defaults: &CatalogDefaults,
        origin: &Origin
    ) -> CatalogDefaultChains {
        CatalogDefaultChains {
            copy_link: self.copy_link.merge(&defaults.copy_link, origin),
            feeds: self.feeds.merge(&defaults.feeds, origin),
            local_page: self.local_page.merge(&defaults.local_page, origin),
            m3u: self.m3u.merge(&defaults.m3u, origin),
            more_label: self.more_label.merge(&defaults.more_label, origin),
            platform_integration: self.platform_integration.merge(&defaults.platform_integration, origin),
            podcast: self.podcast.merge(&defaults.podcast, origin),
            searchable: self.searchable.merge(&defaults.searchable, origin),
            theme: self.theme.merge(&defaults.theme, origin)
        }
    }
}

impl CatalogDefaults {
    pub const ALLOWED_KEYS: &[&str] = &[
        "copy_link",
        "feeds",
        "local_page",
        "m3u",
        "more_label",
        "platform_integration",
        "podcast",
        "searchable",
        "theme"
    ];

    pub fn emit(&self, emitter: &mut Emitter) {
        self.copy_link.emit(emitter);
        self.feeds.emit(emitter);
        self.local_page.emit(emitter);
        self.m3u.emit(emitter);
        self.more_label.emit(emitter);
        self.platform_integration.emit(emitter);
        self.podcast.emit(emitter);
        self.searchable.emit(emitter);
        self.theme.emit(emitter);
    }

    pub fn new() -> CatalogDefaults {
        let scope = Scope::Catalog;

        CatalogDefaults {
            copy_link: Setting::new("copy_link", scope),
            feeds: Setting::new("feeds", scope),
            local_page: Setting::new("local_page", scope),
            m3u: Setting::new("m3u", scope),
            more_label: Setting::new("more_label", scope),
            platform_integration: Setting::new("platform_integration", scope),
            podcast: PodcastDefaults::new(scope),
            searchable: Setting::new("searchable", scope),
            theme: ThemeDefaults::new(scope)
        }
    }

    pub fn propagate(&self, origin: &Origin) -> CatalogDefaultChains {
        CatalogDefaultChains {
            copy_link: self.copy_link.propagate(origin),
            feeds: self.feeds.propagate(origin),
            local_page: self.local_page.propagate(origin),
            m3u: self.m3u.propagate(origin),
            more_label: self.more_label.propagate(origin),
            platform_integration: self.platform_integration.propagate(origin),
            podcast: self.podcast.propagate(origin),
            searchable: self.searchable.propagate(origin),
            theme: self.theme.propagate(origin)
        }
    }

    pub fn read(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &dyn RootElement,
        key: &str
    ) -> Result<(), UnrecognizedOptionError> {
        match key {
            "copy_link" => self.copy_link.from_manifest(element),
            "feeds" => self.feeds.from_manifest(element),
            "local_page" => self.local_page.from_manifest(element),
            "m3u" => self.m3u.from_manifest(element),
            "more_label" => self.more_label.from_manifest(element),
            "platform_integration" => self.platform_integration.from_manifest(element),
            "searchable" => self.searchable.from_manifest(element),
            _ if key.starts_with("podcast.") => self.podcast.from_manifest(element, key)?,
            _ if key.starts_with("theme.") => {
                self.theme.from_manifest_extended(
                    cache,
                    context,
                    dir,
                    element,
                    key
                )?
            }
            _ => {
                let error = UnrecognizedOptionError::bad_key(CatalogDefaults::ALLOWED_KEYS);

                return Err(error);
            }
        }

        Ok(())
    }
}

impl ErrorCollector for CatalogDefaults {
    fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.copy_link.collect_errors(errors, source_path);
        self.feeds.collect_errors(errors, source_path);
        self.local_page.collect_errors(errors, source_path);
        self.m3u.collect_errors(errors, source_path);
        self.more_label.collect_errors(errors, source_path);
        self.platform_integration.collect_errors(errors, source_path);
        self.podcast.collect_errors(errors, source_path);
        self.searchable.collect_errors(errors, source_path);
        self.theme.collect_errors(errors, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.copy_link.count_errors(count);
        self.feeds.count_errors(count);
        self.local_page.count_errors(count);
        self.m3u.count_errors(count);
        self.more_label.count_errors(count);
        self.platform_integration.count_errors(count);
        self.podcast.count_errors(count);
        self.searchable.count_errors(count);
        self.theme.count_errors(count);
    }
}
