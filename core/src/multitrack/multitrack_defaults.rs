// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use enolib::RootElement;

use crate::{
    Cache,
    Context,
    DefaultChain,
    DownloadAccess,
    DownloadCodes,
    DownloadFormats,
    DownloadLink,
    Emitter,
    EnabledBool,
    Error,
    ErrorCollector,
    ExtraDownloads,
    Feeds,
    FilesystemSafeString,
    MultilineString,
    Origin,
    PlatformIntegration,
    PodcastDefaultChains,
    PodcastDefaults,
    Presentation,
    Price,
    Scope,
    ScopedSetting,
    Setting,
    SiteDefaultChains,
    SourcePath,
    ThemeDefaultChains,
    ThemeDefaults,
    TrackDefaultChains,
    UnrecognizedOptionError,
    YesBool
};

#[derive(Clone, Debug)]
pub struct MultitrackAndTrackDefaultChains {
    pub multitrack: MultitrackDefaultChains,
    pub track: TrackDefaultChains
}

#[derive(Clone, Debug)]
pub struct MultitrackDefaultChains {
    pub copy_link: DefaultChain<EnabledBool>,
    pub download_access: DefaultChain<DownloadAccess>,
    pub download_codes: DefaultChain<DownloadCodes>,
    pub download_formats: DefaultChain<DownloadFormats>,
    pub download_links: DefaultChain<Vec<DownloadLink>>,
    pub embedding: DefaultChain<EnabledBool>,
    pub extra_downloads: DefaultChain<ExtraDownloads>,
    pub extras_label: DefaultChain<FilesystemSafeString>,
    pub feeds: DefaultChain<Feeds>,
    pub local_page: DefaultChain<YesBool>,
    pub m3u: DefaultChain<EnabledBool>,
    pub more_label: DefaultChain<String>,
    pub payment_info: DefaultChain<MultilineString>,
    pub platform_integration: DefaultChain<PlatformIntegration>,
    pub podcast: PodcastDefaultChains,
    pub presentation: DefaultChain<Presentation>,
    pub price: DefaultChain<Price>,
    pub searchable: DefaultChain<YesBool>,
    pub speed_controls: DefaultChain<EnabledBool>,
    pub theme: ThemeDefaultChains,
    pub unlock_info: DefaultChain<MultilineString>
}

#[derive(Clone, Debug)]
pub struct MultitrackDefaults {
    pub copy_link: Setting<ScopedSetting, EnabledBool>,
    pub download_access: Setting<ScopedSetting, DownloadAccess>,
    pub download_codes: Setting<ScopedSetting, DownloadCodes>,
    pub download_formats: Setting<ScopedSetting, DownloadFormats>,
    pub download_links: Setting<ScopedSetting, Vec<DownloadLink>>,
    pub embedding: Setting<ScopedSetting, EnabledBool>,
    pub extra_downloads: Setting<ScopedSetting, ExtraDownloads>,
    pub extras_label: Setting<ScopedSetting, FilesystemSafeString>,
    pub feeds: Setting<ScopedSetting, Feeds>,
    pub local_page: Setting<ScopedSetting, YesBool>,
    pub m3u: Setting<ScopedSetting, EnabledBool>,
    pub more_label: Setting<ScopedSetting, String>,
    pub payment_info: Setting<ScopedSetting, MultilineString>,
    pub platform_integration: Setting<ScopedSetting, PlatformIntegration>,
    pub podcast: PodcastDefaults,
    pub presentation: Setting<ScopedSetting, Presentation>,
    pub price: Setting<ScopedSetting, Price>,
    pub searchable: Setting<ScopedSetting, YesBool>,
    pub speed_controls: Setting<ScopedSetting, EnabledBool>,
    pub theme: ThemeDefaults,
    pub unlock_info: Setting<ScopedSetting, MultilineString>
}

impl MultitrackAndTrackDefaultChains {
    pub fn new(site_defaults: SiteDefaultChains) -> MultitrackAndTrackDefaultChains {
        MultitrackAndTrackDefaultChains {
            multitrack: site_defaults.multitrack,
            track: site_defaults.track
        }
    }
}

impl MultitrackDefaultChains {
    pub fn merge(
        &self,
        defaults: &MultitrackDefaults,
        origin: &Origin
    ) -> MultitrackDefaultChains {
        MultitrackDefaultChains {
            copy_link: self.copy_link.merge(&defaults.copy_link, origin),
            download_access: self.download_access.merge(&defaults.download_access, origin),
            download_codes: self.download_codes.merge(&defaults.download_codes, origin),
            download_formats: self.download_formats.merge(&defaults.download_formats, origin),
            download_links: self.download_links.merge(&defaults.download_links, origin),
            embedding: self.embedding.merge(&defaults.embedding, origin),
            extra_downloads: self.extra_downloads.merge(&defaults.extra_downloads, origin),
            extras_label: self.extras_label.merge(&defaults.extras_label, origin),
            feeds: self.feeds.merge(&defaults.feeds, origin),
            local_page: self.local_page.merge(&defaults.local_page, origin),
            m3u: self.m3u.merge(&defaults.m3u, origin),
            more_label: self.more_label.merge(&defaults.more_label, origin),
            payment_info: self.payment_info.merge(&defaults.payment_info, origin),
            platform_integration: self.platform_integration.merge(&defaults.platform_integration, origin),
            podcast: self.podcast.merge(&defaults.podcast, origin),
            presentation: self.presentation.merge(&defaults.presentation, origin),
            price: self.price.merge(&defaults.price, origin),
            searchable: self.searchable.merge(&defaults.searchable, origin),
            speed_controls: self.speed_controls.merge(&defaults.speed_controls, origin),
            theme: self.theme.merge(&defaults.theme, origin),
            unlock_info: self.unlock_info.merge(&defaults.unlock_info, origin)
        }
    }
}

impl MultitrackDefaults {
    pub const ALLOWED_KEYS: &[&str] = &[
        "copy_link",
        "download_access",
        "download_codes",
        "download_formats",
        "download_links",
        "embedding",
        "extra_downloads",
        "extras_label",
        "feeds",
        "local_page",
        "m3u",
        "more_label",
        "payment_info",
        "platform_integration",
        "podcast",
        "presentation",
        "price",
        "searchable",
        "speed_controls",
        "theme",
        "unlock_info"
    ];

    pub fn emit(&self, emitter: &mut Emitter) {
        self.copy_link.emit(emitter);
        self.download_access.emit(emitter);
        self.download_codes.emit(emitter);
        self.download_formats.emit(emitter);
        self.download_links.emit(emitter);
        self.embedding.emit(emitter);
        self.extra_downloads.emit(emitter);
        self.extras_label.emit(emitter);
        self.feeds.emit(emitter);
        self.local_page.emit(emitter);
        self.m3u.emit(emitter);
        self.more_label.emit(emitter);
        self.payment_info.emit(emitter);
        self.platform_integration.emit(emitter);
        self.podcast.emit(emitter);
        self.presentation.emit(emitter);
        self.price.emit(emitter);
        self.searchable.emit(emitter);
        self.speed_controls.emit(emitter);
        self.theme.emit(emitter);
        self.unlock_info.emit(emitter);
    }

    pub fn new() -> MultitrackDefaults {
        let scope = Scope::Multitrack;

        MultitrackDefaults {
            copy_link: Setting::new("copy_link", scope),
            download_access: Setting::new("download_access", scope),
            download_codes: Setting::new("download_codes", scope),
            download_formats: Setting::new("download_formats", scope),
            download_links: Setting::new("download_links", scope),
            embedding: Setting::new("embedding", scope),
            extra_downloads: Setting::new("extra_downloads", scope),
            extras_label: Setting::new("extras_label", scope),
            feeds: Setting::new("feeds", scope),
            local_page: Setting::new("local_page", scope),
            m3u: Setting::new("m3u", scope),
            more_label: Setting::new("more_label", scope),
            payment_info: Setting::new("payment_info", scope),
            platform_integration: Setting::new("platform_integration", scope),
            podcast: PodcastDefaults::new(scope),
            presentation: Setting::new("presentation", scope),
            price: Setting::new("price", scope),
            searchable: Setting::new("searchable", scope),
            speed_controls: Setting::new("speed_controls", scope),
            theme: ThemeDefaults::new(scope),
            unlock_info: Setting::new("unlock_info", scope),
        }
    }

    pub fn propagate(&self, origin: &Origin) -> MultitrackDefaultChains {
        MultitrackDefaultChains {
            copy_link: self.copy_link.propagate(origin),
            download_access: self.download_access.propagate(origin),
            download_codes: self.download_codes.propagate(origin),
            download_formats: self.download_formats.propagate(origin),
            download_links: self.download_links.propagate(origin),
            embedding: self.embedding.propagate(origin),
            extra_downloads: self.extra_downloads.propagate(origin),
            extras_label: self.extras_label.propagate(origin),
            feeds: self.feeds.propagate(origin),
            local_page: self.local_page.propagate(origin),
            m3u: self.m3u.propagate(origin),
            more_label: self.more_label.propagate(origin),
            payment_info: self.payment_info.propagate(origin),
            platform_integration: self.platform_integration.propagate(origin),
            podcast: self.podcast.propagate(origin),
            presentation: self.presentation.propagate(origin),
            price: self.price.propagate(origin),
            searchable: self.searchable.propagate(origin),
            speed_controls: self.speed_controls.propagate(origin),
            theme: self.theme.propagate(origin),
            unlock_info: self.unlock_info.propagate(origin),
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
            "download_access" => self.download_access.from_manifest(element),
            "download_codes" => self.download_codes.from_manifest(element),
            "download_formats" => self.download_formats.from_manifest(element),
            "download_links" => self.download_links.from_manifest(element),
            "embedding" => self.embedding.from_manifest(element),
            "extra_downloads" => self.extra_downloads.from_manifest(element),
            "extras_label" => self.extras_label.from_manifest(element),
            "feeds" => self.feeds.from_manifest(element),
            "local_page" => self.local_page.from_manifest(element),
            "m3u" => self.m3u.from_manifest(element),
            "more_label" => self.more_label.from_manifest(element),
            "payment_info" => self.payment_info.from_manifest(element),
            "platform_integration" => self.platform_integration.from_manifest(element),
            "presentation" => self.presentation.from_manifest(element),
            "price" => self.price.from_manifest(element),
            "searchable" => self.searchable.from_manifest(element),
            "speed_controls" => self.speed_controls.from_manifest(element),
            "unlock_info" => self.unlock_info.from_manifest(element),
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
                let error = UnrecognizedOptionError::bad_key(MultitrackDefaults::ALLOWED_KEYS);

                return Err(error);
            }
        }

        Ok(())
    }
}

impl ErrorCollector for MultitrackDefaults {
    fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.copy_link.collect_errors(errors, source_path);
        self.download_access.collect_errors(errors, source_path);
        self.download_codes.collect_errors(errors, source_path);
        self.download_formats.collect_errors(errors, source_path);
        self.download_links.collect_errors(errors, source_path);
        self.embedding.collect_errors(errors, source_path);
        self.extra_downloads.collect_errors(errors, source_path);
        self.extras_label.collect_errors(errors, source_path);
        self.feeds.collect_errors(errors, source_path);
        self.local_page.collect_errors(errors, source_path);
        self.m3u.collect_errors(errors, source_path);
        self.more_label.collect_errors(errors, source_path);
        self.payment_info.collect_errors(errors, source_path);
        self.platform_integration.collect_errors(errors, source_path);
        self.podcast.collect_errors(errors, source_path);
        self.presentation.collect_errors(errors, source_path);
        self.price.collect_errors(errors, source_path);
        self.searchable.collect_errors(errors, source_path);
        self.speed_controls.collect_errors(errors, source_path);
        self.theme.collect_errors(errors, source_path);
        self.unlock_info.collect_errors(errors, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.copy_link.count_errors(count);
        self.download_access.count_errors(count);
        self.download_codes.count_errors(count);
        self.download_formats.count_errors(count);
        self.download_links.count_errors(count);
        self.embedding.count_errors(count);
        self.extra_downloads.count_errors(count);
        self.extras_label.count_errors(count);
        self.feeds.count_errors(count);
        self.local_page.count_errors(count);
        self.m3u.count_errors(count);
        self.more_label.count_errors(count);
        self.payment_info.count_errors(count);
        self.platform_integration.count_errors(count);
        self.podcast.count_errors(count);
        self.presentation.count_errors(count);
        self.price.count_errors(count);
        self.searchable.count_errors(count);
        self.speed_controls.count_errors(count);
        self.theme.count_errors(count);
        self.unlock_info.count_errors(count);
    }
}
