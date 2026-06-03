// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use enolib::Element;

use crate::{
    Cache,
    Context,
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
    PlatformIntegration,
    PodcastDefaults,
    Price,
    Scope,
    ScopedSetting,
    Setting,
    SourcePath,
    ThemeDefaults,
    UnrecognizedOptionError,
    YesBool
};

#[derive(Clone, Debug)]
pub struct UniversalSettings {
    pub artists: Setting<ScopedSetting, Vec<String>>,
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
    pub price: Setting<ScopedSetting, Price>,
    pub searchable: Setting<ScopedSetting, YesBool>,
    pub theme: ThemeDefaults,
    pub unlock_info: Setting<ScopedSetting, MultilineString>
}

impl UniversalSettings {
    pub const ALLOWED_KEYS: &[&str] = &[
        "artists",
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
        "price",
        "searchable",
        "theme",
        "unlock_info"
    ];

    pub fn emit(&self, emitter: &mut Emitter) {
        self.artists.emit(emitter);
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
        self.price.emit(emitter);
        self.searchable.emit(emitter);
        self.theme.emit(emitter);
        self.unlock_info.emit(emitter);
    }

    pub fn new() -> UniversalSettings {
        let scope = Scope::Universal;

        UniversalSettings {
            artists: Setting::new("artists", scope),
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
            price: Setting::new("price", scope),
            searchable: Setting::new("searchable", scope),
            theme: ThemeDefaults::new(scope),
            unlock_info: Setting::new("unlock_info", scope)
        }
    }

    pub fn read(
        &mut self,
        cache: &Mutex<Cache>,
        context: &Context,
        dir: &Path,
        element: &Element,
        key: &str
    ) -> Result<(), UnrecognizedOptionError> {
        match key {
            "artists" => self.artists.from_manifest(element),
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
            "price" => self.price.from_manifest(element),
            "searchable" => self.searchable.from_manifest(element),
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
                let error = UnrecognizedOptionError::bad_key(UniversalSettings::ALLOWED_KEYS);

                return Err(error);
            }
        }

        Ok(())
    }
}

impl ErrorCollector for UniversalSettings {
    fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.artists.collect_errors(errors, source_path);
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
        self.price.collect_errors(errors, source_path);
        self.searchable.collect_errors(errors, source_path);
        self.theme.collect_errors(errors, source_path);
        self.unlock_info.collect_errors(errors, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.artists.count_errors(count);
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
        self.price.count_errors(count);
        self.searchable.count_errors(count);
        self.theme.count_errors(count);
        self.unlock_info.count_errors(count);
    }
}
