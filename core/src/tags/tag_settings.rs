// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use enolib::Element;

use crate::{
    Emitter,
    MaybeScopedSetting,
    Retag,
    Scope,
    Setting,
    SiteCheck,
    SourcePath,
    TagMode,
    UnrecognizedSettingError
};

#[derive(Clone, Debug)]
pub struct TagSettings {
    pub album: Setting<MaybeScopedSetting, Retag>,
    pub album_artist: Setting<MaybeScopedSetting, Retag>,
    pub artist: Setting<MaybeScopedSetting, Retag>,
    pub image: Setting<MaybeScopedSetting, Retag>,
    pub mode: Setting<MaybeScopedSetting, TagMode>,
    pub title: Setting<MaybeScopedSetting, Retag>,
    pub track: Setting<MaybeScopedSetting, Retag>
}

impl TagSettings {
    pub const ALLOWED_KEYS: &[&str] = &[
        "tags.album",
        "tags.album_artist",
        "tags.artist",
        "tags.image",
        "tags.mode",
        "tags.title",
        "tags.track"
    ];

    pub fn check(
        &self,
        site_check: &mut SiteCheck,
        source_path: &SourcePath
    ) {
        self.album.check(site_check, source_path);
        self.album_artist.check(site_check, source_path);
        self.artist.check(site_check, source_path);
        self.image.check(site_check, source_path);
        self.mode.check(site_check, source_path);
        self.title.check(site_check, source_path);
        self.track.check(site_check, source_path);
    }

    pub fn count_errors(&self, count: &mut usize) {
        self.album.count_errors(count);
        self.album_artist.count_errors(count);
        self.artist.count_errors(count);
        self.image.count_errors(count);
        self.mode.count_errors(count);
        self.title.count_errors(count);
        self.track.count_errors(count);
    }

    pub fn emit(
        &self,
        emitter: &mut Emitter
    ) {
        self.album.emit(emitter);
        self.album_artist.emit(emitter);
        self.artist.emit(emitter);
        self.image.emit(emitter);
        self.mode.emit(emitter);
        self.title.emit(emitter);
        self.track.emit(emitter);
    }

    pub fn from_manifest(
        &mut self,
        element: &Element,
        explicit_scope: bool,
        key: &str
    ) -> Result<(), UnrecognizedSettingError> {
        match key {
            "tags.album" => self.album.from_manifest(element, explicit_scope),
            "tags.album_artist" => self.album_artist.from_manifest(element, explicit_scope),
            "tags.artist" => self.artist.from_manifest(element, explicit_scope),
            "tags.image" => self.image.from_manifest(element, explicit_scope),
            "tags.mode" => self.mode.from_manifest(element, explicit_scope),
            "tags.title" => self.title.from_manifest(element, explicit_scope),
            "tags.track" => self.track.from_manifest(element, explicit_scope),
            _ => {
                let error = UnrecognizedSettingError::bad_key(TagSettings::ALLOWED_KEYS);
                return Err(error);
            }
        }

        Ok(())
    }

    pub fn new(scope: Scope) -> TagSettings {
        TagSettings {
            album: Setting::new("tags.album", scope),
            album_artist: Setting::new("tags.album_artist", scope),
            artist: Setting::new("tags.artist", scope),
            image: Setting::new("tags.image", scope),
            mode: Setting::new("tags.mode", scope),
            title: Setting::new("tags.title", scope),
            track: Setting::new("tags.track", scope)
        }
    }
}
