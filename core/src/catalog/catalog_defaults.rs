// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use enolib::Element;

use crate::{
    Cache,
    Context,
    DefaultChain,
    Emitter,
    EnabledBool,
    ErrorCollector,
    Feeds,
    Origin,
    PlatformIntegration,
    PodcastDefaultChains,
    PodcastDefaults,
    Scope,
    ScopedSetting,
    Setting,
    SiteCheck,
    SourcePath,
    ThemeDefaultChains,
    ThemeDefaults,
    UniversalSettings,
    UnrecognizedSettingError,
    YesBool
};

#[derive(Clone, Debug)]
pub struct CatalogDefaultChains {
    pub copy_link: DefaultChain<EnabledBool>,
    pub discoverable: DefaultChain<YesBool>,
    pub feeds: DefaultChain<Feeds>,
    pub local_page: DefaultChain<YesBool>,
    pub m3u: DefaultChain<EnabledBool>,
    pub more_label: DefaultChain<String>,
    pub platform_integration: DefaultChain<PlatformIntegration>,
    pub podcast: PodcastDefaultChains,
    pub theme: ThemeDefaultChains
}

#[derive(Clone, Debug)]
pub struct CatalogDefaults {
    pub copy_link: Setting<ScopedSetting, EnabledBool>,
    pub discoverable: Setting<ScopedSetting, YesBool>,
    pub feeds: Setting<ScopedSetting, Feeds>,
    pub local_page: Setting<ScopedSetting, YesBool>,
    pub m3u: Setting<ScopedSetting, EnabledBool>,
    pub more_label: Setting<ScopedSetting, String>,
    pub platform_integration: Setting<ScopedSetting, PlatformIntegration>,
    pub podcast: PodcastDefaults,
    pub theme: ThemeDefaults
}

impl CatalogDefaultChains {
    pub fn new() -> CatalogDefaultChains {
        CatalogDefaultChains {
            copy_link: DefaultChain::new(),
            discoverable: DefaultChain::new(),
            feeds: DefaultChain::new(),
            local_page: DefaultChain::new(),
            m3u: DefaultChain::new(),
            more_label: DefaultChain::new(),
            platform_integration: DefaultChain::new(),
            podcast: PodcastDefaultChains::new(),
            theme: ThemeDefaultChains::new()
        }
    }

    pub fn push_catalog_defaults(
        &mut self,
        defaults: &CatalogDefaults,
        origin: &Origin
    ) {
        self.copy_link.push(&defaults.copy_link, origin);
        self.discoverable.push(&defaults.discoverable, origin);
        self.feeds.push(&defaults.feeds, origin);
        self.local_page.push(&defaults.local_page, origin);
        self.m3u.push(&defaults.m3u, origin);
        self.more_label.push(&defaults.more_label, origin);
        self.platform_integration.push(&defaults.platform_integration, origin);
        self.podcast.push_defaults(&defaults.podcast, origin);
        self.theme.push_defaults(&defaults.theme, origin);
    }

    pub fn push_universal_defaults(
        &mut self,
        defaults: &UniversalSettings,
        origin: &Origin
    ) {
        self.copy_link.push(&defaults.copy_link, origin);
        self.discoverable.push(&defaults.discoverable, origin);
        self.feeds.push(&defaults.feeds, origin);
        self.local_page.push(&defaults.local_page, origin);
        self.m3u.push(&defaults.m3u, origin);
        self.more_label.push(&defaults.more_label, origin);
        self.platform_integration.push(&defaults.platform_integration, origin);
        self.podcast.push_defaults(&defaults.podcast, origin);
        self.theme.push_defaults(&defaults.theme, origin);
    }
}

impl CatalogDefaults {
    pub const ALLOWED_KEYS: &[&str] = &[
        "copy_link",
        "discoverable",
        "feeds",
        "local_page",
        "m3u",
        "more_label",
        "platform_integration",
        "podcast",
        "theme"
    ];

    pub fn emit(&self, emitter: &mut Emitter) {
        self.copy_link.emit(emitter);
        self.discoverable.emit(emitter);
        self.feeds.emit(emitter);
        self.local_page.emit(emitter);
        self.m3u.emit(emitter);
        self.more_label.emit(emitter);
        self.platform_integration.emit(emitter);
        self.podcast.emit(emitter);
        self.theme.emit(emitter);
    }

    pub fn new() -> CatalogDefaults {
        let scope = Scope::Catalog;

        CatalogDefaults {
            copy_link: Setting::new("copy_link", scope),
            discoverable: Setting::new("discoverable", scope),
            feeds: Setting::new("feeds", scope),
            local_page: Setting::new("local_page", scope),
            m3u: Setting::new("m3u", scope),
            more_label: Setting::new("more_label", scope),
            platform_integration: Setting::new("platform_integration", scope),
            podcast: PodcastDefaults::new(scope),
            theme: ThemeDefaults::new(scope)
        }
    }

    pub fn read(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &Element,
        key: &str
    ) -> Result<(), UnrecognizedSettingError> {
        match key {
            "copy_link" => self.copy_link.from_manifest(element),
            "discoverable" => self.discoverable.from_manifest(element),
            "feeds" => self.feeds.from_manifest(element),
            "local_page" => self.local_page.from_manifest(element),
            "m3u" => self.m3u.from_manifest(element),
            "more_label" => self.more_label.from_manifest(element),
            "platform_integration" => self.platform_integration.from_manifest(element),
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
                let error = UnrecognizedSettingError::bad_key(CatalogDefaults::ALLOWED_KEYS);

                return Err(error);
            }
        }

        Ok(())
    }
}

impl ErrorCollector for CatalogDefaults {
    fn check(
        &self,
        site_check: &mut SiteCheck,
        source_path: &SourcePath
    ) {
        self.copy_link.check(site_check, source_path);
        self.discoverable.check(site_check, source_path);
        self.feeds.check(site_check, source_path);
        self.local_page.check(site_check, source_path);
        self.m3u.check(site_check, source_path);
        self.more_label.check(site_check, source_path);
        self.platform_integration.check(site_check, source_path);
        self.podcast.check(site_check, source_path);
        self.theme.check(site_check, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.copy_link.count_errors(count);
        self.discoverable.count_errors(count);
        self.feeds.count_errors(count);
        self.local_page.count_errors(count);
        self.m3u.count_errors(count);
        self.more_label.count_errors(count);
        self.platform_integration.count_errors(count);
        self.podcast.count_errors(count);
        self.theme.count_errors(count);
    }
}
