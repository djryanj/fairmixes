// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use enolib::Element;

use crate::{
    Cache,
    Context,
    Emit,
    Emitter,
    EnabledBool,
    Error,
    ErrorCollector,
    ExternalUrl,
    Flag,
    Feeds,
    ImageDescription,
    ImageReference,
    Link,
    MaybeScopedSetting,
    MultilineString,
    Permalink,
    PlatformIntegration,
    PodcastSettings,
    Scope,
    Setting,
    SourcePath,
    Synopsis,
    ThemeSettings,
    UnrecognizedOptionError,
    YesBool
};

#[derive(Clone, Debug)]
pub struct ArtistSettings {
    pub aliases: Setting<MaybeScopedSetting, Vec<String>>,
    pub copy_link: Setting<MaybeScopedSetting, EnabledBool>,
    pub external_page: Setting<MaybeScopedSetting, ExternalUrl>,
    pub false_aliases: Setting<MaybeScopedSetting, Vec<String>>,
    pub feeds: Setting<MaybeScopedSetting, Feeds>,
    pub homepage: Setting<MaybeScopedSetting, Flag>,
    pub image: Setting<MaybeScopedSetting, ImageReference>,
    pub image_description: Setting<MaybeScopedSetting, ImageDescription>,
    pub links: Setting<MaybeScopedSetting, Vec<Link>>,
    pub local_page: Setting<MaybeScopedSetting, YesBool>,
    pub m3u: Setting<MaybeScopedSetting, EnabledBool>,
    pub more: Setting<MaybeScopedSetting, MultilineString>,
    pub more_label: Setting<MaybeScopedSetting, String>,
    pub name: Setting<MaybeScopedSetting, String>,
    pub offline: Setting<MaybeScopedSetting, Flag>,
    pub permalink: Setting<MaybeScopedSetting, Permalink>,
    pub platform_integration: Setting<MaybeScopedSetting, PlatformIntegration>,
    pub podcast: PodcastSettings,
    pub published: Setting<MaybeScopedSetting, DateTime<Utc>>,
    pub searchable: Setting<MaybeScopedSetting, YesBool>,
    pub synopsis: Setting<MaybeScopedSetting, Synopsis>,
    pub theme: ThemeSettings,
    pub unlisted: Setting<MaybeScopedSetting, Flag>,
    pub updated: Setting<MaybeScopedSetting, DateTime<Utc>>
}

impl ArtistSettings {
    pub const ALLOWED_KEYS: &[&str] = &[
        "aliases",
        "copy_link",
        "external_page",
        "false_aliases",
        "feeds",
        "homepage",
        "image",
        "image_description",
        "links",
        "local_page",
        "m3u",
        "more",
        "more_label",
        "name",
        "offline",
        "permalink",
        "platform_integration",
        "podcast",
        "published",
        "searchable",
        "synopsis",
        "theme",
        "unlisted",
        "updated"
    ];

    pub fn new() -> ArtistSettings {
        let scope = Scope::Artist;

        ArtistSettings {
            aliases: Setting::new("aliases", scope),
            copy_link: Setting::new("copy_link", scope),
            external_page: Setting::new("external_page", scope),
            false_aliases: Setting::new("false_aliases", scope),
            feeds: Setting::new("feeds", scope),
            homepage: Setting::new("homepage", scope),
            image: Setting::new("image", scope),
            image_description: Setting::new("image_description", scope),
            links: Setting::new("links", scope),
            local_page: Setting::new("local_page", scope),
            m3u: Setting::new("m3u", scope),
            more: Setting::new("more", scope),
            more_label: Setting::new("more_label", scope),
            name: Setting::new("name", scope),
            offline: Setting::new("offline", scope),
            permalink: Setting::new("permalink", scope),
            platform_integration: Setting::new("platform_integration", scope),
            podcast: PodcastSettings::new(scope),
            published: Setting::new("published", scope),
            searchable: Setting::new("searchable", scope),
            synopsis: Setting::new("synopsis", scope),
            theme: ThemeSettings::new(scope),
            unlisted: Setting::new("unlisted", scope),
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
            "aliases" => self.aliases.from_manifest(element, explicit_scope),
            "copy_link" => self.copy_link.from_manifest(element, explicit_scope),
            "external_page" => self.external_page.from_manifest(element, explicit_scope),
            "false_aliases" => self.false_aliases.from_manifest(element, explicit_scope),
            "feeds" => self.feeds.from_manifest(element, explicit_scope),
            "homepage" => self.homepage.from_manifest(element, explicit_scope),
            "image" => {
                self.image.from_manifest_extended(
                    cache,
                    context,
                    dir,
                    element,
                    explicit_scope
                )
            }
            "image_description" => self.image_description.from_manifest(element, explicit_scope),
            "links" => self.links.from_manifest(element, explicit_scope),
            "local_page" => self.local_page.from_manifest(element, explicit_scope),
            "m3u" => self.m3u.from_manifest(element, explicit_scope),
            "more" => self.more.from_manifest(element, explicit_scope),
            "more_label" => self.more_label.from_manifest(element, explicit_scope),
            "name" => self.name.from_manifest(element, explicit_scope),
            "offline" => self.offline.from_manifest(element, explicit_scope),
            "permalink" => self.permalink.from_manifest(element, explicit_scope),
            "platform_integration" => self.platform_integration.from_manifest(element, explicit_scope),
            "published" => self.published.from_manifest(element, explicit_scope),
            "searchable" => self.searchable.from_manifest(element, explicit_scope),
            "synopsis" => self.synopsis.from_manifest(element, explicit_scope),
            "unlisted" => self.unlisted.from_manifest(element, explicit_scope),
            "updated" => self.updated.from_manifest(element, explicit_scope),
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
                let error = UnrecognizedOptionError::bad_key(ArtistSettings::ALLOWED_KEYS);

                return Err(error);
            }
        }

        Ok(())
    }
}

impl Emit for ArtistSettings {
    fn emit(&self, emitter: &mut Emitter) {
        self.aliases.emit(emitter);
        self.copy_link.emit(emitter);
        self.external_page.emit(emitter);
        self.false_aliases.emit(emitter);
        self.feeds.emit(emitter);
        self.homepage.emit(emitter);
        self.image.emit(emitter);
        self.image_description.emit(emitter);
        self.links.emit(emitter);
        self.local_page.emit(emitter);
        self.m3u.emit(emitter);
        self.more.emit(emitter);
        self.more_label.emit(emitter);
        self.name.emit(emitter);
        self.offline.emit(emitter);
        self.permalink.emit(emitter);
        self.platform_integration.emit(emitter);
        self.podcast.emit(emitter);
        self.published.emit(emitter);
        self.searchable.emit(emitter);
        self.synopsis.emit(emitter);
        self.theme.emit(emitter);
        self.unlisted.emit(emitter);
        self.updated.emit(emitter)
    }
}

impl ErrorCollector for ArtistSettings {
    fn collect_errors(
        &self,
        errors: &mut Vec<Error>,
        source_path: &SourcePath
    ) {
        self.aliases.collect_errors(errors, source_path);
        self.copy_link.collect_errors(errors, source_path);
        self.external_page.collect_errors(errors, source_path);
        self.false_aliases.collect_errors(errors, source_path);
        self.feeds.collect_errors(errors, source_path);
        self.homepage.collect_errors(errors, source_path);
        self.image.collect_errors(errors, source_path);
        self.image_description.collect_errors(errors, source_path);
        self.links.collect_errors(errors, source_path);
        self.local_page.collect_errors(errors, source_path);
        self.m3u.collect_errors(errors, source_path);
        self.more.collect_errors(errors, source_path);
        self.more_label.collect_errors(errors, source_path);
        self.name.collect_errors(errors, source_path);
        self.offline.collect_errors(errors, source_path);
        self.permalink.collect_errors(errors, source_path);
        self.platform_integration.collect_errors(errors, source_path);
        self.podcast.collect_errors(errors, source_path);
        self.published.collect_errors(errors, source_path);
        self.searchable.collect_errors(errors, source_path);
        self.synopsis.collect_errors(errors, source_path);
        self.theme.collect_errors(errors, source_path);
        self.unlisted.collect_errors(errors, source_path);
        self.updated.collect_errors(errors, source_path);
    }

    fn count_errors(&self, count: &mut usize) {
        self.aliases.count_errors(count);
        self.copy_link.count_errors(count);
        self.external_page.count_errors(count);
        self.false_aliases.count_errors(count);
        self.feeds.count_errors(count);
        self.homepage.count_errors(count);
        self.image.count_errors(count);
        self.image_description.count_errors(count);
        self.links.count_errors(count);
        self.local_page.count_errors(count);
        self.m3u.count_errors(count);
        self.more.count_errors(count);
        self.more_label.count_errors(count);
        self.name.count_errors(count);
        self.offline.count_errors(count);
        self.permalink.count_errors(count);
        self.platform_integration.count_errors(count);
        self.podcast.count_errors(count);
        self.published.count_errors(count);
        self.searchable.count_errors(count);
        self.synopsis.count_errors(count);
        self.theme.count_errors(count);
        self.unlisted.count_errors(count);
        self.updated.count_errors(count);
    }
}
