// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use chrono::{DateTime, NaiveDate, Utc};
use enolib::Element;

use crate::{
    Cache,
    Context,
    DownloadAccess,
    DownloadCodes,
    DownloadFormats,
    DownloadLink,
    Emit,
    Emitter,
    EnabledBool,
    Error,
    ErrorCollector,
    ExternalUrl,
    ExtraDownloads,
    FilesystemSafeString,
    Flag,
    ImageDescription,
    ImageReference,
    Link,
    MaybeScopedSetting,
    MultilineString,
    Permalink,
    PlatformIntegration,
    Price,
    Scope,
    Setting,
    SourcePath,
    StreamingQuality,
    Synopsis,
    TagAgenda,
    ThemeSettings,
    TrackNumbering,
    UnrecognizedOptionError,
    YesBool
};

#[derive(Clone, Debug)]
pub struct TrackSettings {
    /// Names/aliases that should be mapped to this track, as specified as an
    /// override in the manifest
    pub artists: Setting<MaybeScopedSetting, Vec<String>>,
    pub copy_link: Setting<MaybeScopedSetting, EnabledBool>,
    pub cover: Setting<MaybeScopedSetting, ImageReference>,
    pub cover_description: Setting<MaybeScopedSetting, ImageDescription>,
    pub download_access: Setting<MaybeScopedSetting, DownloadAccess>,
    pub download_codes: Setting<MaybeScopedSetting, DownloadCodes>,
    pub download_formats: Setting<MaybeScopedSetting, DownloadFormats>,
    pub download_links: Setting<MaybeScopedSetting, Vec<DownloadLink>>,
    pub embedding: Setting<MaybeScopedSetting, EnabledBool>,
    pub external_page: Setting<MaybeScopedSetting, ExternalUrl>,
    pub extra_downloads: Setting<MaybeScopedSetting, ExtraDownloads>,
    pub extras_label: Setting<MaybeScopedSetting, FilesystemSafeString>,
    pub homepage: Setting<MaybeScopedSetting, Flag>,
    pub links: Setting<MaybeScopedSetting, Vec<Link>>,
    pub local_page: Setting<MaybeScopedSetting, YesBool>,
    pub more: Setting<MaybeScopedSetting, MultilineString>,
    pub more_label: Setting<MaybeScopedSetting, String>,
    pub number: Setting<MaybeScopedSetting, u32>,
    pub numbering: Setting<MaybeScopedSetting, TrackNumbering>,
    pub offline: Setting<MaybeScopedSetting, Flag>,
    pub payment_info: Setting<MaybeScopedSetting, MultilineString>,
    pub permalink: Setting<MaybeScopedSetting, Permalink>,
    pub platform_integration: Setting<MaybeScopedSetting, PlatformIntegration>,
    pub podcast_explicit: Setting<MaybeScopedSetting, YesBool>,
    pub price: Setting<MaybeScopedSetting, Price>,
    pub published: Setting<MaybeScopedSetting, DateTime<Utc>>,
    pub released: Setting<MaybeScopedSetting, NaiveDate>,
    pub searchable: Setting<MaybeScopedSetting, YesBool>,
    pub speed_controls: Setting<MaybeScopedSetting, EnabledBool>,
    pub streamable: Setting<MaybeScopedSetting, YesBool>,
    pub streaming_quality: Setting<MaybeScopedSetting, StreamingQuality>,
    pub synopsis: Setting<MaybeScopedSetting, Synopsis>,
    pub tags: Setting<MaybeScopedSetting, TagAgenda>,
    pub theme: ThemeSettings,
    pub title: Setting<MaybeScopedSetting, String>,
    pub unlisted: Setting<MaybeScopedSetting, Flag>,
    pub unlock_info: Setting<MaybeScopedSetting, MultilineString>,
    pub updated: Setting<MaybeScopedSetting, DateTime<Utc>>
}

impl TrackSettings {
    pub const ALLOWED_KEYS: &[&str] = &[
        "artists",
        "copy_link",
        "cover",
        "cover_description",
        "download_access",
        "download_codes",
        "download_formats",
        "download_links",
        "embedding",
        "external_page",
        "extra_downloads",
        "extras_label",
        "homepage",
        "links",
        "local_page",
        "more",
        "more_label",
        "number",
        "numbering",
        "offline",
        "payment_info",
        "permalink",
        "platform_integration",
        "podcast.explicit",
        "price",
        "published",
        "released",
        "searchable",
        "speed_controls",
        "streamable",
        "streaming_quality",
        "synopsis",
        "tags",
        "theme",
        "title",
        "unlisted",
        "unlock_info",
        "updated"
    ];

    pub fn new() -> TrackSettings {
        let scope = Scope::Track;

        TrackSettings {
            artists: Setting::new("artists", scope),
            copy_link: Setting::new("copy_link", scope),
            cover: Setting::new("cover", scope),
            cover_description: Setting::new("cover_description", scope),
            download_access: Setting::new("download_access", scope),
            download_codes: Setting::new("download_codes", scope),
            download_formats: Setting::new("download_formats", scope),
            download_links: Setting::new("download_links", scope),
            embedding: Setting::new("embedding", scope),
            external_page: Setting::new("external_page", scope),
            extra_downloads: Setting::new("extra_downloads", scope),
            extras_label: Setting::new("extras_label", scope),
            homepage: Setting::new("homepage", scope),
            links: Setting::new("links", scope),
            local_page: Setting::new("local_page", scope),
            more: Setting::new("more", scope),
            more_label: Setting::new("more_label", scope),
            number: Setting::new("number", scope),
            numbering: Setting::new("numbering", scope),
            offline: Setting::new("offline", scope),
            payment_info: Setting::new("payment_info", scope),
            permalink: Setting::new("permalink", scope),
            platform_integration: Setting::new("platform_integration", scope),
            podcast_explicit: Setting::new("podcast.explicit", scope),
            price: Setting::new("price", scope),
            published: Setting::new("published", scope),
            released: Setting::new("released", scope),
            searchable: Setting::new("searchable", scope),
            speed_controls: Setting::new("speed_controls", scope),
            streamable: Setting::new("streamable", scope),
            streaming_quality: Setting::new("streaming_quality", scope),
            synopsis: Setting::new("synopsis", scope),
            tags: Setting::new("tags", scope),
            theme: ThemeSettings::new(scope),
            title: Setting::new("title", scope),
            unlisted: Setting::new("unlisted", scope),
            unlock_info: Setting::new("unlock_info", scope),
            updated: Setting::new("updated", scope)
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
            "artists" => self.artists.from_manifest(element, explicit_scope),
            "copy_link" => self.copy_link.from_manifest(element, explicit_scope),
            "cover" => {
                self.cover.from_manifest_extended(
                    cache,
                    context,
                    dir,
                    element,
                    explicit_scope
                )
            }
            "cover_description" => self.cover_description.from_manifest(element, explicit_scope),
            "download_access" => self.download_access.from_manifest(element, explicit_scope),
            "download_codes" => self.download_codes.from_manifest(element, explicit_scope),
            "download_formats" => self.download_formats.from_manifest(element, explicit_scope),
            "download_links" => self.download_links.from_manifest(element, explicit_scope),
            "embedding" => self.embedding.from_manifest(element, explicit_scope),
            "external_page" => self.external_page.from_manifest(element, explicit_scope),
            "extra_downloads" => self.extra_downloads.from_manifest(element, explicit_scope),
            "extras_label" => self.extras_label.from_manifest(element, explicit_scope),
            "homepage" => self.homepage.from_manifest(element, explicit_scope),
            "links" => self.links.from_manifest(element, explicit_scope),
            "local_page" => self.local_page.from_manifest(element, explicit_scope),
            "more" => self.more.from_manifest(element, explicit_scope),
            "number" => self.number.from_manifest(element, explicit_scope),
            "numbering" => self.numbering.from_manifest(element, explicit_scope),
            "more_label" => self.more_label.from_manifest(element, explicit_scope),
            "offline" => self.offline.from_manifest(element, explicit_scope),
            "payment_info" => self.payment_info.from_manifest(element, explicit_scope),
            "permalink" => self.permalink.from_manifest(element, explicit_scope),
            "platform_integration" => self.platform_integration.from_manifest(element, explicit_scope),
            "podcast.explicit" => self.podcast_explicit.from_manifest(element, explicit_scope),
            "price" => self.price.from_manifest(element, explicit_scope),
            "published" => self.published.from_manifest(element, explicit_scope),
            "released" => self.released.from_manifest(element, explicit_scope),
            "searchable" => self.searchable.from_manifest(element, explicit_scope),
            "speed_controls" => self.speed_controls.from_manifest(element, explicit_scope),
            "streamable" => self.streamable.from_manifest(element, explicit_scope),
            "streaming_quality" => self.streaming_quality.from_manifest(element, explicit_scope),
            "synopsis" => self.synopsis.from_manifest(element, explicit_scope),
            "tags" => self.tags.from_manifest(element, explicit_scope),
            "title" => self.title.from_manifest(element, explicit_scope),
            "unlisted" => self.unlisted.from_manifest(element, explicit_scope),
            "unlock_info" => self.unlock_info.from_manifest(element, explicit_scope),
            "updated" => self.updated.from_manifest(element, explicit_scope),
            _ if key.starts_with("theme.") => {
                self.theme.from_manifest_extended(
                    cache,
                    context,
                    dir,
                    element,
                    explicit_scope,
                    key
                )?
            }
            _ => {
                let error = UnrecognizedOptionError::bad_key(TrackSettings::ALLOWED_KEYS);

                return Err(error);
            }
        }

        Ok(())
    }
}

impl Emit for TrackSettings {
    fn emit(&self, emitter: &mut Emitter) {
        self.artists.emit(emitter);
        self.copy_link.emit(emitter);
        self.cover.emit(emitter);
        self.cover_description.emit(emitter);
        self.download_access.emit(emitter);
        self.download_codes.emit(emitter);
        self.download_formats.emit(emitter);
        self.download_links.emit(emitter);
        self.embedding.emit(emitter);
        self.external_page.emit(emitter);
        self.extra_downloads.emit(emitter);
        self.extras_label.emit(emitter);
        self.homepage.emit(emitter);
        self.links.emit(emitter);
        self.local_page.emit(emitter);
        self.more.emit(emitter);
        self.more_label.emit(emitter);
        self.number.emit(emitter);
        self.numbering.emit(emitter);
        self.offline.emit(emitter);
        self.payment_info.emit(emitter);
        self.permalink.emit(emitter);
        self.platform_integration.emit(emitter);
        self.podcast_explicit.emit(emitter);
        self.price.emit(emitter);
        self.published.emit(emitter);
        self.released.emit(emitter);
        self.searchable.emit(emitter);
        self.speed_controls.emit(emitter);
        self.streamable.emit(emitter);
        self.streaming_quality.emit(emitter);
        self.synopsis.emit(emitter);
        self.tags.emit(emitter);
        self.theme.emit(emitter);
        self.title.emit(emitter);
        self.unlisted.emit(emitter);
        self.unlock_info.emit(emitter);
        self.updated.emit(emitter);
    }
}

impl ErrorCollector for TrackSettings {
    fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.artists.collect_errors(errors, source_path);
        self.copy_link.collect_errors(errors, source_path);
        self.cover.collect_errors(errors, source_path);
        self.cover_description.collect_errors(errors, source_path);
        self.download_access.collect_errors(errors, source_path);
        self.download_codes.collect_errors(errors, source_path);
        self.download_formats.collect_errors(errors, source_path);
        self.download_links.collect_errors(errors, source_path);
        self.embedding.collect_errors(errors, source_path);
        self.external_page.collect_errors(errors, source_path);
        self.extra_downloads.collect_errors(errors, source_path);
        self.extras_label.collect_errors(errors, source_path);
        self.homepage.collect_errors(errors, source_path);
        self.links.collect_errors(errors, source_path);
        self.local_page.collect_errors(errors, source_path);
        self.more.collect_errors(errors, source_path);
        self.more_label.collect_errors(errors, source_path);
        self.number.collect_errors(errors, source_path);
        self.numbering.collect_errors(errors, source_path);
        self.offline.collect_errors(errors, source_path);
        self.payment_info.collect_errors(errors, source_path);
        self.permalink.collect_errors(errors, source_path);
        self.platform_integration.collect_errors(errors, source_path);
        self.podcast_explicit.collect_errors(errors, source_path);
        self.price.collect_errors(errors, source_path);
        self.published.collect_errors(errors, source_path);
        self.released.collect_errors(errors, source_path);
        self.searchable.collect_errors(errors, source_path);
        self.speed_controls.collect_errors(errors, source_path);
        self.streamable.collect_errors(errors, source_path);
        self.streaming_quality.collect_errors(errors, source_path);
        self.synopsis.collect_errors(errors, source_path);
        self.tags.collect_errors(errors, source_path);
        self.theme.collect_errors(errors, source_path);
        self.title.collect_errors(errors, source_path);
        self.unlisted.collect_errors(errors, source_path);
        self.unlock_info.collect_errors(errors, source_path);
        self.updated.collect_errors(errors, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.artists.count_errors(count);
        self.copy_link.count_errors(count);
        self.cover.count_errors(count);
        self.cover_description.count_errors(count);
        self.download_access.count_errors(count);
        self.download_codes.count_errors(count);
        self.download_formats.count_errors(count);
        self.download_links.count_errors(count);
        self.embedding.count_errors(count);
        self.external_page.count_errors(count);
        self.extra_downloads.count_errors(count);
        self.extras_label.count_errors(count);
        self.homepage.count_errors(count);
        self.links.count_errors(count);
        self.local_page.count_errors(count);
        self.more.count_errors(count);
        self.more_label.count_errors(count);
        self.number.count_errors(count);
        self.numbering.count_errors(count);
        self.offline.count_errors(count);
        self.payment_info.count_errors(count);
        self.permalink.count_errors(count);
        self.platform_integration.count_errors(count);
        self.podcast_explicit.count_errors(count);
        self.price.count_errors(count);
        self.published.count_errors(count);
        self.released.count_errors(count);
        self.searchable.count_errors(count);
        self.speed_controls.count_errors(count);
        self.streamable.count_errors(count);
        self.streaming_quality.count_errors(count);
        self.synopsis.count_errors(count);
        self.tags.count_errors(count);
        self.theme.count_errors(count);
        self.title.count_errors(count);
        self.unlisted.count_errors(count);
        self.unlock_info.count_errors(count);
        self.updated.count_errors(count);
    }
}
