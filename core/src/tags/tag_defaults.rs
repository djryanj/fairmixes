// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use enolib::Element;

use crate::{
    DefaultChain,
    Emitter,
    Origin,
    Retag,
    Scope,
    ScopedSetting,
    Setting,
    SiteCheck,
    SourcePath,
    TagMode,
    UnrecognizedSettingError
};

#[derive(Clone, Debug)]
pub struct TagDefaultChains {
    pub album: DefaultChain<Retag>,
    pub album_artist: DefaultChain<Retag>,
    pub artist: DefaultChain<Retag>,
    pub image: DefaultChain<Retag>,
    pub mode: DefaultChain<TagMode>,
    pub title: DefaultChain<Retag>,
    pub track: DefaultChain<Retag>
}

#[derive(Clone, Debug)]
pub struct TagDefaults {
    pub album: Setting<ScopedSetting, Retag>,
    pub album_artist: Setting<ScopedSetting, Retag>,
    pub artist: Setting<ScopedSetting, Retag>,
    pub image: Setting<ScopedSetting, Retag>,
    pub mode: Setting<ScopedSetting, TagMode>,
    pub title: Setting<ScopedSetting, Retag>,
    pub track: Setting<ScopedSetting, Retag>
}

impl TagDefaultChains {
    pub fn new() -> TagDefaultChains {
        TagDefaultChains {
            album: DefaultChain::new(),
            album_artist: DefaultChain::new(),
            artist: DefaultChain::new(),
            image: DefaultChain::new(),
            mode: DefaultChain::new(),
            title: DefaultChain::new(),
            track: DefaultChain::new()
        }
    }

    pub fn push_defaults(
        &mut self,
        defaults: &TagDefaults,
        origin: &Origin
    ) {
        self.album.push(&defaults.album, origin);
        self.album_artist.push(&defaults.album_artist, origin);
        self.artist.push(&defaults.artist, origin);
        self.image.push(&defaults.image, origin);
        self.mode.push(&defaults.mode, origin);
        self.title.push(&defaults.title, origin);
        self.track.push(&defaults.track, origin);
    }
}

impl TagDefaults {
    pub const ALLOWED_KEYS: &[&str] = &[
        "tags.album",
        "tags.album_artist",
        "tags.artist",
        "tags.image",
        "tags.mode",
        "tags.title",
        "tags.track",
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

    pub fn emit(&self, emitter: &mut Emitter) {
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
        key: &str
    ) -> Result<(), UnrecognizedSettingError> {
        match key {
            "tags.album" => self.album.from_manifest(element),
            "tags.album_artist" => self.album_artist.from_manifest(element),
            "tags.artist" => self.artist.from_manifest(element),
            "tags.image" => self.image.from_manifest(element),
            "tags.mode" => self.mode.from_manifest(element),
            "tags.title" => self.title.from_manifest(element),
            "tags.track" => self.track.from_manifest(element),
            _ => {
                let error = UnrecognizedSettingError::bad_key(TagDefaults::ALLOWED_KEYS);
                return Err(error);
            }
        }

        Ok(())
    }

    pub fn new(scope: Scope) -> TagDefaults {
        TagDefaults {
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
