// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use enolib::Element;

use crate::{
    Cache,
    Context,
    DefaultChain,
    DownloadAccess,
    DownloadCodes,
    DownloadFormats,
    DownloadLink,
    Emit,
    Emitter,
    EnabledBool,
    Error,
    ErrorCollector,
    ExtraDownloads,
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
    UniversalSettings,
    UnrecognizedOptionError,
    YesBool
};

#[derive(Clone, Debug)]
pub struct TrackDefaultChains {
    pub artists: DefaultChain<Vec<String>>,
    pub copy_link: DefaultChain<EnabledBool>,
    pub download_access: DefaultChain<DownloadAccess>,
    pub download_codes: DefaultChain<DownloadCodes>,
    pub download_formats: DefaultChain<DownloadFormats>,
    pub download_links: DefaultChain<Vec<DownloadLink>>,
    pub embedding: DefaultChain<EnabledBool>,
    pub extra_downloads: DefaultChain<ExtraDownloads>,
    pub extras_label: DefaultChain<FilesystemSafeString>,
    pub local_page: DefaultChain<YesBool>,
    pub more_label: DefaultChain<String>,
    pub numbering: DefaultChain<TrackNumbering>,
    pub payment_info: DefaultChain<MultilineString>,
    pub platform_integration: DefaultChain<PlatformIntegration>,
    pub podcast_explicit: DefaultChain<YesBool>,
    pub price: DefaultChain<Price>,
    pub searchable: DefaultChain<YesBool>,
    pub streamable: DefaultChain<YesBool>,
    pub speed_controls: DefaultChain<EnabledBool>,
    pub streaming_quality: DefaultChain<StreamingQuality>,
    pub tags: DefaultChain<TagAgenda>,
    pub theme: ThemeDefaultChains,
    pub unlock_info: DefaultChain<MultilineString>
}

#[derive(Clone, Debug)]
pub struct TrackDefaults {
    pub artists: Setting<ScopedSetting, Vec<String>>,
    pub copy_link: Setting<ScopedSetting, EnabledBool>,
    pub download_access: Setting<ScopedSetting, DownloadAccess>,
    pub download_codes: Setting<ScopedSetting, DownloadCodes>,
    pub download_formats: Setting<ScopedSetting, DownloadFormats>,
    pub download_links: Setting<ScopedSetting, Vec<DownloadLink>>,
    pub embedding: Setting<ScopedSetting, EnabledBool>,
    pub extra_downloads: Setting<ScopedSetting, ExtraDownloads>,
    pub extras_label: Setting<ScopedSetting, FilesystemSafeString>,
    pub local_page: Setting<ScopedSetting, YesBool>,
    pub more_label: Setting<ScopedSetting, String>,
    pub numbering: Setting<ScopedSetting, TrackNumbering>,
    pub payment_info: Setting<ScopedSetting, MultilineString>,
    pub platform_integration: Setting<ScopedSetting, PlatformIntegration>,
    pub podcast_explicit: Setting<ScopedSetting, YesBool>,
    pub price: Setting<ScopedSetting, Price>,
    pub searchable: Setting<ScopedSetting, YesBool>,
    pub streamable: Setting<ScopedSetting, YesBool>,
    pub speed_controls: Setting<ScopedSetting, EnabledBool>,
    pub streaming_quality: Setting<ScopedSetting, StreamingQuality>,
    pub tags: Setting<ScopedSetting, TagAgenda>,
    pub theme: ThemeDefaults,
    pub unlock_info: Setting<ScopedSetting, MultilineString>
}


impl TrackDefaultChains {
    pub fn new() -> TrackDefaultChains {
        TrackDefaultChains {
            artists: DefaultChain::new(),
            copy_link: DefaultChain::new(),
            download_access: DefaultChain::new(),
            download_codes: DefaultChain::new(),
            download_formats: DefaultChain::new(),
            download_links: DefaultChain::new(),
            embedding: DefaultChain::new(),
            extra_downloads: DefaultChain::new(),
            extras_label: DefaultChain::new(),
            local_page: DefaultChain::new(),
            more_label: DefaultChain::new(),
            numbering: DefaultChain::new(),
            payment_info: DefaultChain::new(),
            platform_integration: DefaultChain::new(),
            podcast_explicit: DefaultChain::new(),
            price: DefaultChain::new(),
            searchable: DefaultChain::new(),
            streamable: DefaultChain::new(),
            speed_controls: DefaultChain::new(),
            streaming_quality: DefaultChain::new(),
            tags: DefaultChain::new(),
            theme: ThemeDefaultChains::new(),
            unlock_info: DefaultChain::new()
        }
    }

    pub fn push_track_defaults(
        &mut self,
        defaults: &TrackDefaults,
        origin: &Origin
    ) {
        self.artists.push(&defaults.artists, origin);
        self.copy_link.push(&defaults.copy_link, origin);
        self.download_access.push(&defaults.download_access, origin);
        self.download_codes.push(&defaults.download_codes, origin);
        self.download_formats.push(&defaults.download_formats, origin);
        self.download_links.push(&defaults.download_links, origin);
        self.embedding.push(&defaults.embedding, origin);
        self.extra_downloads.push(&defaults.extra_downloads, origin);
        self.extras_label.push(&defaults.extras_label, origin);
        self.local_page.push(&defaults.local_page, origin);
        self.more_label.push(&defaults.more_label, origin);
        self.numbering.push(&defaults.numbering, origin);
        self.payment_info.push(&defaults.payment_info, origin);
        self.platform_integration.push(&defaults.platform_integration, origin);
        self.podcast_explicit.push(&defaults.podcast_explicit, origin);
        self.price.push(&defaults.price, origin);
        self.searchable.push(&defaults.searchable, origin);
        self.streamable.push(&defaults.streamable, origin);
        self.speed_controls.push(&defaults.speed_controls, origin);
        self.streaming_quality.push(&defaults.streaming_quality, origin);
        self.tags.push(&defaults.tags, origin);
        self.theme.push_defaults(&defaults.theme, origin);
        self.unlock_info.push(&defaults.unlock_info, origin);
    }

    pub fn push_universal_defaults(
        &mut self,
        defaults: &UniversalSettings,
        origin: &Origin
    ) {
        self.artists.push(&defaults.artists, origin);
        self.copy_link.push(&defaults.copy_link, origin);
        self.download_access.push(&defaults.download_access, origin);
        self.download_codes.push(&defaults.download_codes, origin);
        self.download_formats.push(&defaults.download_formats, origin);
        self.download_links.push(&defaults.download_links, origin);
        self.embedding.push(&defaults.embedding, origin);
        self.extra_downloads.push(&defaults.extra_downloads, origin);
        self.extras_label.push(&defaults.extras_label, origin);
        self.local_page.push(&defaults.local_page, origin);
        self.more_label.push(&defaults.more_label, origin);
        self.payment_info.push(&defaults.payment_info, origin);
        self.platform_integration.push(&defaults.platform_integration, origin);
        self.podcast_explicit.push(&defaults.podcast.explicit, origin);
        self.price.push(&defaults.price, origin);
        self.searchable.push(&defaults.searchable, origin);
        self.theme.push_defaults(&defaults.theme, origin);
        self.unlock_info.push(&defaults.unlock_info, origin);
    }
}

impl TrackDefaults {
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
        "local_page",
        "more_label",
        "numbering",
        "payment_info",
        "platform_integration",
        "podcast.explicit",
        "price",
        "searchable",
        "streamable",
        "speed_controls",
        "streaming_quality",
        "tags",
        "theme",
        "unlock_info"
    ];

    pub fn new() -> TrackDefaults {
        let scope = Scope::Track;

        TrackDefaults {
            artists: Setting::new("artists", scope),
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
            streamable: Setting::new("streamable", scope),
            speed_controls: Setting::new("speed_controls", scope),
            streaming_quality: Setting::new("streaming_quality", scope),
            tags: Setting::new("tags", scope),
            theme: ThemeDefaults::new(scope),
            unlock_info: Setting::new("unlock_info", scope),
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
            "numbering" => self.numbering.from_manifest(element),
            "local_page" => self.local_page.from_manifest(element),
            "more_label" => self.more_label.from_manifest(element),
            "payment_info" => self.payment_info.from_manifest(element),
            "platform_integration" => self.platform_integration.from_manifest(element),
            "podcast.explicit" => self.podcast_explicit.from_manifest(element),
            "price" => self.price.from_manifest(element),
            "searchable" => self.searchable.from_manifest(element),
            "streamable" => self.streamable.from_manifest(element),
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

impl Emit for TrackDefaults {
    fn emit(&self, emitter: &mut Emitter) {
        self.artists.emit(emitter);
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
        self.streamable.emit(emitter);
        self.speed_controls.emit(emitter);
        self.streaming_quality.emit(emitter);
        self.tags.emit(emitter);
        self.theme.emit(emitter);
        self.unlock_info.emit(emitter);
    }
}

impl ErrorCollector for TrackDefaults {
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
        self.local_page.collect_errors(errors, source_path);
        self.more_label.collect_errors(errors, source_path);
        self.numbering.collect_errors(errors, source_path);
        self.payment_info.collect_errors(errors, source_path);
        self.platform_integration.collect_errors(errors, source_path);
        self.podcast_explicit.collect_errors(errors, source_path);
        self.price.collect_errors(errors, source_path);
        self.searchable.collect_errors(errors, source_path);
        self.streamable.collect_errors(errors, source_path);
        self.speed_controls.collect_errors(errors, source_path);
        self.streaming_quality.collect_errors(errors, source_path);
        self.tags.collect_errors(errors, source_path);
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
        self.local_page.count_errors(count);
        self.more_label.count_errors(count);
        self.numbering.count_errors(count);
        self.payment_info.count_errors(count);
        self.platform_integration.count_errors(count);
        self.podcast_explicit.count_errors(count);
        self.price.count_errors(count);
        self.searchable.count_errors(count);
        self.streamable.count_errors(count);
        self.speed_controls.count_errors(count);
        self.streaming_quality.count_errors(count);
        self.tags.count_errors(count);
        self.theme.count_errors(count);
        self.unlock_info.count_errors(count);
    }
}
