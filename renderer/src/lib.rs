// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};
use std::path::Path;

use chrono::{DateTime, Utc};
use indoc::formatdoc;

use faircamp_core::{
    Locale,
    ProcArtist,
    ProcArtistImage,
    ProcAudioFormat,
    ProcBackgroundAsset,
    ProcSite
};
use faircamp_translations::Translations;
use faircamp_util::ffs;
use faircamp_util::{ensure_empty_dir, hard_link_or_copy};

mod artist;
mod asset_hashes;
mod build;
mod catalog;
mod embed_layout;
mod favicon;
mod feeds;
mod img_attributes;
mod layout;
mod m3u;
mod opengraph;
mod pages;
mod paths;
mod multitrack;
mod scripts;
mod site;
mod styles;
mod theming_widget;
mod track;
mod widgets;

use artist::render_artist;
use asset_hashes::AssetHashes;
use build::Build;
use catalog::render_catalog;
use embed_layout::EmbedLayout;
use img_attributes::ImgAttributes;
use layout::{Layout, RelatedFeeds};
use m3u::M3U_PLAYLIST_FILENAME;
use multitrack::render_multitrack;
use opengraph::OpenGraphMeta;
use opengraph::{
    artist_opengraph_image,
    cover_opengraph_image
};
use paths::{
    ArtistPrefix,
    CatalogPrefix,
    IndexSuffix,
    MultitrackPrefix,
    Prefix,
    RootPrefix,
    TrackPrefix
};
use paths::background_image_target_filename;
use site::render_site;
use track::render_track;
use widgets::Truncation;

pub use build::Stats;

pub enum RenderError {
    FilesystemError(ffs::Error),
    UserAssetCollisions(Vec<String>)
}

impl Display for RenderError {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        match self {
            RenderError::FilesystemError(error) => {
                write!(formatter, "{error}")
            }
            RenderError::UserAssetCollisions(collisions) => {
                let collisions_joined = collisions
                    .iter()
                    .map(|filename| format!("'{filename}'"))
                    .collect::<Vec<_>>()
                    .join(", ");

                let message = formatdoc!(r#"
                    One or more filenames of your custom site assets collide with filenames already used by faircamp itself: {collisions_joined}
                    Please rename the respective site assets, making sure to update all references pointing to it (both in site_metadata and in your own files, if applies).
                "#);

                write!(formatter, "{message}")
            }
        }
    }
}

impl From<ffs::Error> for RenderError {
    fn from(error: ffs::Error) -> RenderError {
        RenderError::FilesystemError(error)
    }
}

/// Takes `seconds` and adaptively formats them as `M:SS`, or `H:MM:SS` if
/// longer than one hour.
fn format_duration_mss_hmmss_adaptive(seconds: f32) -> String {
    const SECONDS_HOUR: u32 = 60 * 60;

    let seconds_u32 = seconds as u32;

    if seconds_u32 > SECONDS_HOUR {
        let hour = seconds_u32 / SECONDS_HOUR;
        let minute = (seconds_u32 % SECONDS_HOUR) / 60;
        let second = seconds_u32 % 60;
        format!("{hour}:{minute:02}:{second:02}")
    } else {
        let minute = seconds_u32 / 60;
        let second = seconds_u32 % 60;
        format!("{minute}:{second:02}")
    }
}

/// Takes `seconds` and adaptively formats them as "1hrs 2min 3sec",
/// "2min 3sec", "3sec", etc. leaving out components that are zero.
fn format_duration_hrs_min_sec_adaptive(
    seconds: f32,
    translations: &Translations
) -> String {
    const SECONDS_HOUR: u32 = 60 * 60;
    const SECONDS_MINUTE: u32 = 60;

    let seconds_u32 = seconds as u32;

    let mut components = Vec::new();

    if seconds_u32 > SECONDS_HOUR {
        let t_hrs = &translations.hrs;
        let hours = seconds_u32 / SECONDS_HOUR;
        let hrs = format!("{hours} {t_hrs}");

        components.push(hrs)
    }

    if seconds_u32 > SECONDS_MINUTE {
        let minutes_wrapped = (seconds_u32 % SECONDS_HOUR) / SECONDS_MINUTE;

        if minutes_wrapped > 0 {
            let t_min = &translations.min;
            let min = format!("{minutes_wrapped} {t_min}");

            components.push(min)
        }
    }

    let seconds_wrapped = seconds_u32 % SECONDS_MINUTE;

    if seconds_wrapped > 0 {
        let t_sec = &translations.sec;
        let sec = format!("{seconds_wrapped} {t_sec}");

        components.push(sec)
    }

    components.join(" ")
}

pub enum ArtistLookup<'a> {
    Found(&'a ProcArtist),
    NotFound(&'a str)
}

impl<'a> ArtistLookup<'a> {
    pub fn external_page(&self) -> Option<&String> {
        match self {
            ArtistLookup::Found(artist) => artist.external_page.as_ref(),
            ArtistLookup::NotFound(_) => None
        }
    }

    pub fn found(artist: &'a ProcArtist) -> ArtistLookup<'a> {
        ArtistLookup::Found(artist)
    }

    pub fn homepage(&self) -> bool {
        match self {
            ArtistLookup::Found(artist) => artist.homepage,
            ArtistLookup::NotFound(_) => false
        }
    }

    pub fn image(&self) -> Option<&ProcArtistImage> {
        match self {
            ArtistLookup::Found(artist) => artist.image.as_ref(),
            ArtistLookup::NotFound(_) => None
        }
    }

    pub fn local_page(&self) -> bool {
        match self {
            ArtistLookup::Found(artist) => artist.external_page.is_none(),
            ArtistLookup::NotFound(_) => false
        }
    }

    pub fn name(&self) -> &str {
        match self {
            ArtistLookup::Found(artist) => &artist.name,
            ArtistLookup::NotFound(name) => name
        }
    }

    pub fn not_found(name: &'a str) -> ArtistLookup<'a> {
        ArtistLookup::NotFound(name)
    }

    pub fn permalink(&self) -> Option<&str> {
        match self {
            ArtistLookup::Found(artist) => Some(&artist.permalink),
            ArtistLookup::NotFound(_) => None
        }
    }

    pub fn public(&self) -> bool {
        match self {
            ArtistLookup::Found(artist) => artist.public(),
            ArtistLookup::NotFound(_) => false
        }
    }

    pub fn unlisted(&self) -> bool {
        match self {
            ArtistLookup::Found(artist) => artist.unlisted(),
            ArtistLookup::NotFound(_) => false
        }
    }
}

/// A one-liner describing the format for someone unfamiliar with audio formats.
fn download_format_description(
    audio_format: &ProcAudioFormat,
    translations: &Translations
) -> String {
    match audio_format {
        ProcAudioFormat::Aac |
        ProcAudioFormat::OggVorbis => translations.audio_format_average.to_string(),
        ProcAudioFormat::Aiff |
        ProcAudioFormat::Wav => translations.audio_format_uncompressed.to_string(),
        ProcAudioFormat::Alac => translations.audio_format_alac.to_string(),
        ProcAudioFormat::Flac => translations.audio_format_flac.to_string(),
        ProcAudioFormat::Mp3 { .. } => translations.audio_format_mp3.to_string(),
        ProcAudioFormat::Opus { bitrate } => {
            // We make the cut between "frugal" and "standard" at the
            // midpoint between 48 and 96Kbps, and the cut between
            // "standard" and "hifi" between 96 and 128Kbps

            match bitrate {
                Some(bitrate) if *bitrate.end() < 72 => {
                    translations.audio_format_opus_frugal.to_string()
                }
                Some(bitrate) if *bitrate.start() > 112 => {
                    translations.audio_format_opus_hifi.to_string()
                }
                Some(bitrate) if *bitrate.start() > 72 => {
                    translations.audio_format_opus_standard.to_string()
                }
                _ => translations.audio_format_opus_generic.to_string()
            }
        }
    }
}

/// Match an artist name (e.g. from the artist list of a multitrack or track
/// release) against the explicitly defined, non-unlisted artists on the
/// site (both through their names and aliases) and if found return it
fn get_public_artist<'a>(
    site: &'a ProcSite,
    name: &'a str
) -> ArtistLookup<'a> {
    if let Some(artist) = site.artists
        .iter()
        .find(|artist| {
            (artist.name == name || artist.aliases.iter().any(|alias| alias == name)) &&
            artist.public()
        })
    {
        ArtistLookup::found(artist)
    } else {
        ArtistLookup::not_found(name)
    }
}

pub fn redirect_html(
    build: &Build,
    opengraph_meta: Option<OpenGraphMeta>,
    site: &ProcSite,
    url: &str
) -> String {
    let locale = &build.locale;
    let language_code = &locale.language_code;
    let translations = &locale.translations;

    let t_redirect = &translations.redirect;
    let t_redirecting_to_xxx = translations.redirecting_to_xxx(url);

    let opengraph_meta = if let Some(meta) = &opengraph_meta {
        meta.tags(site, language_code)
    } else {
        String::new()
    };

    formatdoc!(r#"
        <!doctype html>
        <html lang="{language_code}">
            <head>
                <title>{t_redirect}</title>
                <meta charset="utf-8">
                <meta http-equiv="refresh" content="0; url={url}">
                <script type="text/javascript">window.location.href="{url}";</script>
                {opengraph_meta}
            </head>
            <body>
                {t_redirecting_to_xxx}
            </body>
        </html>
    "#)
}

// Main entry point to generate the static site
pub fn render(
    build_dir: &Path,
    debug_translations: bool,
    invocation_time: DateTime<Utc>,
    site: &ProcSite,
    theming_widget: bool
) -> Result<Stats, RenderError> {
    let locale = if debug_translations {
        Locale::keys()
    } else {
        Locale::from_code(&site.language_code)
    };

    let mut build = Build::new(
        build_dir,
        invocation_time,
        locale,
        theming_widget
    );

    ensure_empty_dir(&build.dir)?;

    render_site(&mut build, site)?;

    Ok(build.stats)
}

fn write_background_image(
    asset: &ProcBackgroundAsset,
    build: &mut Build
) -> Result<(), ffs::Error> {
    let target_filename = background_image_target_filename(asset);

    // If the filename is already reserved, we know we have already written it
    // (the same background image may be reused for different theme
    // variations), then we can simply return.
    if !build.reserve_filename(&target_filename) { return Ok(()); }

    let target_path = build.dir.join(&target_filename);

    hard_link_or_copy(&asset.path, target_path)?;

    build.stats.add_image(asset.size);

    Ok(())
}
