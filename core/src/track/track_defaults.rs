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
    FilesystemSafeString,
    MultilineString,
    Origin,
    PlatformIntegration,
    Price,
    Scope,
    ScopedSetting,
    Setting,
    SourcePath,
    StreamingQuality,
    TagAgenda,
    ThemeDefaultChains,
    ThemeDefaults,
    TrackNumbering,
    UnrecognizedOptionError,
    YesBool
};

#[derive(Clone, Debug)]
pub struct TrackDefaultChains {
    pub copy_link: DefaultChain<EnabledBool>,
    pub download_access: DefaultChain<DownloadAccess>,
    pub download_codes: DefaultChain<DownloadCodes>,
    pub download_formats: DefaultChain<DownloadFormats>,
    pub download_links: DefaultChain<Vec<DownloadLink>>,
    pub embedding: DefaultChain<EnabledBool>,
    pub extra_downloads: DefaultChain<EnabledBool>,
    pub extras_label: DefaultChain<FilesystemSafeString>,
    pub local_page: DefaultChain<YesBool>,
    pub more_label: DefaultChain<String>,
    pub numbering: DefaultChain<TrackNumbering>,
    pub payment_info: DefaultChain<MultilineString>,
    pub platform_integration: DefaultChain<PlatformIntegration>,
    pub podcast_explicit: DefaultChain<YesBool>,
    pub price: DefaultChain<Price>,
    pub searchable: DefaultChain<YesBool>,
    pub speed_controls: DefaultChain<EnabledBool>,
    pub streaming_quality: DefaultChain<StreamingQuality>,
    pub tags: DefaultChain<TagAgenda>,
    pub theme: ThemeDefaultChains,
    pub unlock_info: DefaultChain<MultilineString>
}

#[derive(Clone, Debug)]
pub struct TrackDefaults {
    pub copy_link: Setting<ScopedSetting, EnabledBool>,
    pub download_access: Setting<ScopedSetting, DownloadAccess>,
    pub download_codes: Setting<ScopedSetting, DownloadCodes>,
    pub download_formats: Setting<ScopedSetting, DownloadFormats>,
    pub download_links: Setting<ScopedSetting, Vec<DownloadLink>>,
    pub embedding: Setting<ScopedSetting, EnabledBool>,
    pub extra_downloads: Setting<ScopedSetting, EnabledBool>,
    pub extras_label: Setting<ScopedSetting, FilesystemSafeString>,
    pub local_page: Setting<ScopedSetting, YesBool>,
    pub more_label: Setting<ScopedSetting, String>,
    pub numbering: Setting<ScopedSetting, TrackNumbering>,
    pub payment_info: Setting<ScopedSetting, MultilineString>,
    pub platform_integration: Setting<ScopedSetting, PlatformIntegration>,
    pub podcast_explicit: Setting<ScopedSetting, YesBool>,
    pub price: Setting<ScopedSetting, Price>,
    pub searchable: Setting<ScopedSetting, YesBool>,
    pub speed_controls: Setting<ScopedSetting, EnabledBool>,
    pub streaming_quality: Setting<ScopedSetting, StreamingQuality>,
    pub tags: Setting<ScopedSetting, TagAgenda>,
    pub theme: ThemeDefaults,
    pub unlock_info: Setting<ScopedSetting, MultilineString>
}


impl TrackDefaultChains {
    pub fn merge(
        &self,
        defaults: &TrackDefaults,
        origin: &Origin
    ) -> TrackDefaultChains {
        TrackDefaultChains {
            copy_link: self.copy_link.merge(&defaults.copy_link, origin),
            download_access: self.download_access.merge(&defaults.download_access, origin),
            download_codes: self.download_codes.merge(&defaults.download_codes, origin),
            download_formats: self.download_formats.merge(&defaults.download_formats, origin),
            download_links: self.download_links.merge(&defaults.download_links, origin),
            embedding: self.embedding.merge(&defaults.embedding, origin),
            extra_downloads: self.extra_downloads.merge(&defaults.extra_downloads, origin),
            extras_label: self.extras_label.merge(&defaults.extras_label, origin),
            local_page: self.local_page.merge(&defaults.local_page, origin),
            more_label: self.more_label.merge(&defaults.more_label, origin),
            numbering: self.numbering.merge(&defaults.numbering, origin),
            payment_info: self.payment_info.merge(&defaults.payment_info, origin),
            platform_integration: self.platform_integration.merge(&defaults.platform_integration, origin),
            podcast_explicit: self.podcast_explicit.merge(&defaults.podcast_explicit, origin),
            price: self.price.merge(&defaults.price, origin),
            searchable: self.searchable.merge(&defaults.searchable, origin),
            speed_controls: self.speed_controls.merge(&defaults.speed_controls, origin),
            streaming_quality: self.streaming_quality.merge(&defaults.streaming_quality, origin),
            tags: self.tags.merge(&defaults.tags, origin),
            theme: self.theme.merge(&defaults.theme, origin),
            unlock_info: self.unlock_info.merge(&defaults.unlock_info, origin),
        }
    }
}

impl TrackDefaults {
    pub const ALLOWED_KEYS: &[&str] = &[
        "copy_link",
        "download_access",
        "download_codes",
        "download_formats",
        "download_links",
        "embedding",
        "extra_downloads",
        "extras_label",
        "local_page",
        "more_label",
        "numbering",
        "payment_info",
        "platform_integration",
        "podcast.explicit",
        "price",
        "searchable",
        "speed_controls",
        "streaming_quality",
        "tags",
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
        self.local_page.emit(emitter);
        self.more_label.emit(emitter);
        self.numbering.emit(emitter);
        self.payment_info.emit(emitter);
        self.platform_integration.emit(emitter);
        self.podcast_explicit.emit(emitter);
        self.price.emit(emitter);
        self.searchable.emit(emitter);
        self.speed_controls.emit(emitter);
        self.streaming_quality.emit(emitter);
        self.tags.emit(emitter);
        self.theme.emit(emitter);
        self.unlock_info.emit(emitter);
    }

    pub fn new() -> TrackDefaults {
        let scope = Scope::Track;

        TrackDefaults {
            copy_link: Setting::new("copy_link", scope),
            download_access: Setting::new("download_access", scope),
            download_codes: Setting::new("download_codes", scope),
            download_formats: Setting::new("download_formats", scope),
            download_links: Setting::new("download_links", scope),
            embedding: Setting::new("embedding", scope),
            extra_downloads: Setting::new("extra_downloads", scope),
            extras_label: Setting::new("extras_label", scope),
            local_page: Setting::new("local_page", scope),
            more_label: Setting::new("more_label", scope),
            numbering: Setting::new("numbering", scope),
            payment_info: Setting::new("payment_info", scope),
            platform_integration: Setting::new("platform_integration", scope),
            podcast_explicit: Setting::new("podcast.explicit", scope),
            price: Setting::new("price", scope),
            searchable: Setting::new("searchable", scope),
            speed_controls: Setting::new("speed_controls", scope),
            streaming_quality: Setting::new("streaming_quality", scope),
            tags: Setting::new("tags", scope),
            theme: ThemeDefaults::new(scope),
            unlock_info: Setting::new("unlock_info", scope),
        }
    }

    pub fn propagate(&self, origin: &Origin) -> TrackDefaultChains {
        TrackDefaultChains {
            copy_link: self.copy_link.propagate(origin),
            download_access: self.download_access.propagate(origin),
            download_codes: self.download_codes.propagate(origin),
            download_formats: self.download_formats.propagate(origin),
            download_links: self.download_links.propagate(origin),
            embedding: self.embedding.propagate(origin),
            extra_downloads: self.extra_downloads.propagate(origin),
            extras_label: self.extras_label.propagate(origin),
            local_page: self.local_page.propagate(origin),
            more_label: self.more_label.propagate(origin),
            numbering: self.numbering.propagate(origin),
            payment_info: self.payment_info.propagate(origin),
            platform_integration: self.platform_integration.propagate(origin),
            podcast_explicit: self.podcast_explicit.propagate(origin),
            price: self.price.propagate(origin),
            searchable: self.searchable.propagate(origin),
            speed_controls: self.speed_controls.propagate(origin),
            streaming_quality: self.streaming_quality.propagate(origin),
            tags: self.tags.propagate(origin),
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
            "numbering" => self.numbering.from_manifest(element),
            "local_page" => self.local_page.from_manifest(element),
            "more_label" => self.more_label.from_manifest(element),
            "payment_info" => self.payment_info.from_manifest(element),
            "platform_integration" => self.platform_integration.from_manifest(element),
            "podcast.explicit" => self.podcast_explicit.from_manifest(element),
            "price" => self.price.from_manifest(element),
            "searchable" => self.searchable.from_manifest(element),
            "speed_controls" => self.speed_controls.from_manifest(element),
            "streaming_quality" => self.streaming_quality.from_manifest(element),
            "tags" => self.tags.from_manifest(element),
            "unlock_info" => self.unlock_info.from_manifest(element),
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
                let error = UnrecognizedOptionError::bad_key(TrackDefaults::ALLOWED_KEYS);

                return Err(error);
            }
        }

        Ok(())
    }
}

impl ErrorCollector for TrackDefaults {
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
        self.local_page.collect_errors(errors, source_path);
        self.more_label.collect_errors(errors, source_path);
        self.numbering.collect_errors(errors, source_path);
        self.payment_info.collect_errors(errors, source_path);
        self.platform_integration.collect_errors(errors, source_path);
        self.podcast_explicit.collect_errors(errors, source_path);
        self.price.collect_errors(errors, source_path);
        self.searchable.collect_errors(errors, source_path);
        self.speed_controls.collect_errors(errors, source_path);
        self.streaming_quality.collect_errors(errors, source_path);
        self.tags.collect_errors(errors, source_path);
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
        self.local_page.count_errors(count);
        self.more_label.count_errors(count);
        self.numbering.count_errors(count);
        self.payment_info.count_errors(count);
        self.platform_integration.count_errors(count);
        self.podcast_explicit.count_errors(count);
        self.price.count_errors(count);
        self.searchable.count_errors(count);
        self.speed_controls.count_errors(count);
        self.streaming_quality.count_errors(count);
        self.tags.count_errors(count);
        self.theme.count_errors(count);
        self.unlock_info.count_errors(count);
    }
}
