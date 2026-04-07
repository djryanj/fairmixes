// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use chrono::NaiveDate;
use enolib::RootElement;

use crate::{
    Cache,
    Context,
    DescribedImage,
    DownloadAccess,
    DownloadCodes,
    DownloadFormat,
    DownloadLinks,
    Emitter,
    Error,
    ErrorCollector,
    ExtraDownloads,
    Flag,
    Feeds,
    Link,
    MaybeScopedSetting,
    MultilineString,
    Permalink,
    PodcastOptions,
    Presentation,
    Price,
    Scope,
    Setting,
    SourcePath,
    StreamingQuality,
    Synopsis,
    ThemeOptions,
    TrackNumbering,
    UnrecognizedOptionError
};

#[derive(Clone, Debug)]
pub struct MultitrackOptions {
    /// Artist names/aliases that should be mapped to this multitrack, as specified as
    /// an override in the manifest.
    pub artists: Setting<MaybeScopedSetting, Vec<String>>,
    pub cover: Setting<MaybeScopedSetting, DescribedImage>,
    pub copy_link: Setting<MaybeScopedSetting, bool>,
    pub date: Setting<MaybeScopedSetting, NaiveDate>,
    pub download_access: Setting<MaybeScopedSetting, DownloadAccess>,
    pub download_codes: Setting<MaybeScopedSetting, DownloadCodes>,
    pub download_formats: Setting<MaybeScopedSetting, Vec<DownloadFormat>>,
    pub download_links: Setting<MaybeScopedSetting, DownloadLinks>,
    pub embedding: Setting<MaybeScopedSetting, bool>,
    pub extra_downloads: Setting<MaybeScopedSetting, ExtraDownloads>,
    pub extras_label: Setting<MaybeScopedSetting, String>,
    pub feeds: Setting<MaybeScopedSetting, Feeds>,
    pub index_page: Setting<MaybeScopedSetting, Flag>,
    pub links: Setting<MaybeScopedSetting, Link>,
    pub m3u: Setting<MaybeScopedSetting, bool>,
    pub more: Setting<MaybeScopedSetting, MultilineString>,
    pub more_label: Setting<MaybeScopedSetting, String>,
    pub offline: Setting<MaybeScopedSetting, Flag>,
    pub opengraph: Setting<MaybeScopedSetting, bool>,
    pub payment_info: Setting<MaybeScopedSetting, MultilineString>,
    pub permalink: Setting<MaybeScopedSetting, Permalink>,
    pub podcast: PodcastOptions,
    pub presentation: Setting<MaybeScopedSetting, Presentation>,
    pub price: Setting<MaybeScopedSetting, Price>,
    pub speed_controls: Setting<MaybeScopedSetting, bool>,
    pub streaming_quality: Setting<MaybeScopedSetting, StreamingQuality>,
    pub synopsis: Setting<MaybeScopedSetting, Synopsis>,
    pub theme: ThemeOptions,
    pub title: Setting<MaybeScopedSetting, String>,
    pub track_numbering: Setting<MaybeScopedSetting, TrackNumbering>,
    pub unlisted: Setting<MaybeScopedSetting, Flag>,
    pub unlock_info: Setting<MaybeScopedSetting, MultilineString>
}

impl MultitrackOptions {
    pub const ALLOWED_KEYS: &[&str] = &[
        "artists",
        "cover",
        "copy_link",
        "date",
        "download_access",
        "download_codes",
        "download_formats",
        "download_links",
        "embedding",
        "extra_downloads",
        "extras_label",
        "feeds",
        "index_page",
        "links",
        "m3u",
        "more",
        "more_label",
        "offline",
        "opengraph",
        "payment_info",
        "permalink",
        "podcast",
        "presentation",
        "price",
        "speed_controls",
        "streaming_quality",
        "synopsis",
        "theme",
        "title",
        "track_numbering",
        "unlisted",
        "unlock_info"
    ];

    pub fn emit(&self, emitter: &mut Emitter) {
        self.artists.emit(emitter);
        self.copy_link.emit(emitter);
        self.cover.emit(emitter);
        self.date.emit(emitter);
        self.download_access.emit(emitter);
        self.download_codes.emit(emitter);
        self.download_formats.emit(emitter);
        self.download_links.emit(emitter);
        self.embedding.emit(emitter);
        self.extra_downloads.emit(emitter);
        self.extras_label.emit(emitter);
        self.feeds.emit(emitter);
        self.index_page.emit(emitter);
        self.links.emit(emitter);
        self.m3u.emit(emitter);
        self.more.emit(emitter);
        self.more_label.emit(emitter);
        self.offline.emit(emitter);
        self.opengraph.emit(emitter);
        self.payment_info.emit(emitter);
        self.permalink.emit(emitter);
        self.podcast.emit(emitter);
        self.presentation.emit(emitter);
        self.price.emit(emitter);
        self.speed_controls.emit(emitter);
        self.streaming_quality.emit(emitter);
        self.synopsis.emit(emitter);
        self.theme.emit(emitter);
        self.title.emit(emitter);
        self.track_numbering.emit(emitter);
        self.unlisted.emit(emitter);
        self.unlock_info.emit(emitter);
    }

    pub fn new() -> MultitrackOptions {
        let scope = Scope::Multitrack;

        MultitrackOptions {
            artists: Setting::new("artists", scope),
            copy_link: Setting::new("copy_link", scope),
            cover: Setting::new("cover", scope),
            date: Setting::new("date", scope),
            download_access: Setting::new("download_access", scope),
            download_codes: Setting::new("download_codes", scope),
            download_formats: Setting::new("download_formats", scope),
            download_links: Setting::new("download_links", scope),
            embedding: Setting::new("embedding", scope),
            extra_downloads: Setting::new("extra_downloads", scope),
            extras_label: Setting::new("extras_label", scope),
            feeds: Setting::new("feeds", scope),
            index_page: Setting::new("index_page", scope),
            links: Setting::new("links", scope),
            m3u: Setting::new("m3u", scope),
            more: Setting::new("more", scope),
            more_label: Setting::new("more_label", scope),
            offline: Setting::new("offline", scope),
            opengraph: Setting::new("opengraph", scope),
            payment_info: Setting::new("payment_info", scope),
            permalink: Setting::new("permalink", scope),
            podcast: PodcastOptions::new(scope),
            presentation: Setting::new("presentation", scope),
            price: Setting::new("price", scope),
            speed_controls: Setting::new("speed_controls", scope),
            streaming_quality: Setting::new("streaming_quality", scope),
            synopsis: Setting::new("synopsis", scope),
            theme: ThemeOptions::new(scope),
            title: Setting::new("title", scope),
            track_numbering: Setting::new("track_numbering", scope),
            unlisted: Setting::new("unlisted", scope),
            unlock_info: Setting::new("unlock_info", scope)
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
            "date" => self.date.from_manifest(element, explicit_scope),
            "download_access" => self.download_access.from_manifest(element, explicit_scope),
            "download_codes" => self.download_codes.from_manifest(element, explicit_scope),
            "download_formats" => self.download_formats.from_manifest(element, explicit_scope),
            "download_links" => self.download_links.from_manifest(element, explicit_scope),
            "embedding" => self.embedding.from_manifest(element, explicit_scope),
            "extra_downloads" => self.extra_downloads.from_manifest(element, explicit_scope),
            "extras_label" => self.extras_label.from_manifest(element, explicit_scope),
            "feeds" => self.feeds.from_manifest(element, explicit_scope),
            "index_page" => self.index_page.from_manifest(element, explicit_scope),
            "links" => self.links.from_manifest(element, explicit_scope),
            "m3u" => self.m3u.from_manifest(element, explicit_scope),
            "more" => self.more.from_manifest(element, explicit_scope),
            "more_label" => self.more_label.from_manifest(element, explicit_scope),
            "offline" => self.offline.from_manifest(element, explicit_scope),
            "opengraph" => self.opengraph.from_manifest(element, explicit_scope),
            "payment_info" => self.payment_info.from_manifest(element, explicit_scope),
            "permalink" => self.permalink.from_manifest(element, explicit_scope),
            "presentation" => self.presentation.from_manifest(element, explicit_scope),
            "price" => self.price.from_manifest(element, explicit_scope),
            "speed_controls" => self.speed_controls.from_manifest(element, explicit_scope),
            "streaming_quality" => self.streaming_quality.from_manifest(element, explicit_scope),
            "synopsis" => self.synopsis.from_manifest(element, explicit_scope),
            "title" => self.title.from_manifest(element, explicit_scope),
            "track_numbering" => self.track_numbering.from_manifest(element, explicit_scope),
            "unlisted" => self.unlisted.from_manifest(element, explicit_scope),
            "unlock_info" => self.unlock_info.from_manifest(element, explicit_scope),
            _ if key.starts_with("podcast.") => self.podcast.from_manifest(element, explicit_scope, key)?,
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
                let error = UnrecognizedOptionError::bad_key(MultitrackOptions::ALLOWED_KEYS);

                return Err(error);
            }
        }

        Ok(())
    }
}

impl ErrorCollector for MultitrackOptions {
    fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.artists.collect_errors(errors, source_path);
        self.copy_link.collect_errors(errors, source_path);
        self.cover.collect_errors(errors, source_path);
        self.date.collect_errors(errors, source_path);
        self.download_access.collect_errors(errors, source_path);
        self.download_codes.collect_errors(errors, source_path);
        self.download_formats.collect_errors(errors, source_path);
        self.download_links.collect_errors(errors, source_path);
        self.embedding.collect_errors(errors, source_path);
        self.extra_downloads.collect_errors(errors, source_path);
        self.extras_label.collect_errors(errors, source_path);
        self.feeds.collect_errors(errors, source_path);
        self.index_page.collect_errors(errors, source_path);
        self.links.collect_errors(errors, source_path);
        self.m3u.collect_errors(errors, source_path);
        self.more.collect_errors(errors, source_path);
        self.more_label.collect_errors(errors, source_path);
        self.offline.collect_errors(errors, source_path);
        self.opengraph.collect_errors(errors, source_path);
        self.payment_info.collect_errors(errors, source_path);
        self.permalink.collect_errors(errors, source_path);
        self.podcast.collect_errors(errors, source_path);
        self.presentation.collect_errors(errors, source_path);
        self.price.collect_errors(errors, source_path);
        self.speed_controls.collect_errors(errors, source_path);
        self.streaming_quality.collect_errors(errors, source_path);
        self.synopsis.collect_errors(errors, source_path);
        self.theme.collect_errors(errors, source_path);
        self.title.collect_errors(errors, source_path);
        self.track_numbering.collect_errors(errors, source_path);
        self.unlisted.collect_errors(errors, source_path);
        self.unlock_info.collect_errors(errors, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.artists.count_errors(count);
        self.copy_link.count_errors(count);
        self.cover.count_errors(count);
        self.date.count_errors(count);
        self.download_access.count_errors(count);
        self.download_codes.count_errors(count);
        self.download_formats.count_errors(count);
        self.download_links.count_errors(count);
        self.embedding.count_errors(count);
        self.extra_downloads.count_errors(count);
        self.extras_label.count_errors(count);
        self.feeds.count_errors(count);
        self.index_page.count_errors(count);
        self.links.count_errors(count);
        self.m3u.count_errors(count);
        self.more.count_errors(count);
        self.more_label.count_errors(count);
        self.offline.count_errors(count);
        self.opengraph.count_errors(count);
        self.payment_info.count_errors(count);
        self.permalink.count_errors(count);
        self.podcast.count_errors(count);
        self.presentation.count_errors(count);
        self.price.count_errors(count);
        self.speed_controls.count_errors(count);
        self.streaming_quality.count_errors(count);
        self.synopsis.count_errors(count);
        self.theme.count_errors(count);
        self.title.count_errors(count);
        self.track_numbering.count_errors(count);
        self.unlisted.count_errors(count);
        self.unlock_info.count_errors(count);
    }
}
