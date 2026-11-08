// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-FileCopyrightText: 2023 James Fenn
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Ordering;
use std::fmt::{Display, Formatter};

use indoc::{formatdoc, indoc};

use faircamp_core::{
    DownloadLink,
    Link,
    ProcArtistImage,
    ProcCover,
    ProcMultitrack,
    ProcRelease,
    ProcSite,
    ProcTrack
};
use faircamp_translations::Translations;
use faircamp_util::{
    format_bytes,
    html_double_escape_inside_attribute,
    html_escape_inside_attribute,
    html_escape_outside_attribute
};

use crate::{
    ArtistLookup,
    Build,
    ImgAttributes,
    IndexSuffix,
    Prefix,
    MultitrackPrefix,
    RootPrefix,
    TrackPrefix
};
use crate::get_public_artist;
use crate::paths::{
    cover_image_160_target_filename,
    index_html_suffix
};

// With this we are able to store the (visible) length of each name
// (for determining truncation), while holding a rendered form of the
// artist name which might be a (longer) markup string (e.g. when it's a
// link)
pub struct TruncatableMarkup {
    pub name_length: usize,
    pub name_markup: String
}

pub struct TruncatedList {
    pub html: String,
    pub truncated: bool
}

pub enum Truncation {
    Pass,
    Truncate {
        max_chars: usize,
        others_link_attributes: String
    }
}

impl Display for TruncatedList {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.html)
    }
}

/// Static reusable markup for a speed button we put into the release, track
/// and embedded players
pub const SPEED_CONTROLS: &str = indoc!(r#"
    <button class="speed">
        <span class="multiplier">1.0</span><span class="x">x</span>
    </button>
"#);

pub fn artist_image(
    artist_image: &ProcArtistImage,
    artist_prefix: Prefix
) -> String {
    let alt;
    let aria_hidden;

    if let Some(description) = &artist_image.description {
        let description_escaped = html_escape_inside_attribute(description);
        alt = format!(r#"alt="{description_escaped}""#);
        aria_hidden = String::new();
    } else {
        alt = String::new();
        aria_hidden = String::from(r#"aria-hidden="true""#);
    }

    let ImgAttributes { src: src_fixed, srcset: srcset_fixed } = ImgAttributes::for_artist_fixed(
        artist_image,
        artist_prefix
    );

    let ImgAttributes { srcset: srcset_fluid, .. } = ImgAttributes::for_artist_fluid(
        artist_image,
        artist_prefix
    );

    formatdoc!(r#"
        <span {aria_hidden} class="home_image">
            <picture>
                <source media="(min-width: 60rem)"
                        sizes="27rem"
                        srcset="{srcset_fixed}" />
                <source media="(min-width: 30rem)"
                        sizes="100vw"
                        srcset="{srcset_fluid}" />
                <img
                    {alt}
                    class="home_image"
                    sizes="100vw"
                    src="{src_fixed}"
                    srcset="{srcset_fixed}">
            </picture>
        </span>
    "#)
}

/// Note that this currently is only called/used for releases without an
/// external page configured, which is why we unconditionally link to
/// the (local) #more section and use no target="_blank" attributes
pub fn compact_release_identifier(
    build: &Build,
    index_suffix: IndexSuffix,
    multitrack: &ProcMultitrack,
    multitrack_link: &str,
    multitrack_prefix: MultitrackPrefix,
    root_prefix: RootPrefix,
    site: &ProcSite
) -> String {
    let index_html_suffix = index_html_suffix(site);

    let others_link_attributes = format!(r#"href="{multitrack_prefix}{index_html_suffix}#more""#);

    let artists_truncation = Truncation::Truncate {
        max_chars: 40,
        others_link_attributes
    };
    let artists = list_multitrack_artists(
        build,
        index_suffix,
        multitrack,
        root_prefix,
        site,
        artists_truncation
    );
    let multitrack_title_escaped = html_escape_outside_attribute(&multitrack.title);
    let cover = multitrack_cover_image_tiny_decorative(
        multitrack,
        multitrack_link,
        multitrack_prefix
    );

    format!(r#"
        <div class="release_compact">
            {cover}
            <div>
                <div style="font-size: 1.17rem;">
                    <a href="{multitrack_link}">
                        {multitrack_title_escaped}
                    </a>
                </div>
                <div class="artists" style="font-size: 1.14rem;">
                    {artists}
                </div>
            </div>
        </div>
    "#)
}

/// Note that this currently is only called/used for tracks without an
/// external page configured, which is why we unconditionally link to
/// the (local) #more section and use no target="_blank" attributes
pub fn compact_track_identifier(
    build: &Build,
    index_suffix: IndexSuffix,
    multitrack: Option<&ProcMultitrack>,
    root_prefix: RootPrefix,
    site: &ProcSite,
    track: &ProcTrack,
    track_link: &str,
    track_prefix: TrackPrefix
) -> String {
    let index_html_suffix = index_html_suffix(site);

    let others_link_attributes = format!(r#"href="{track_prefix}{index_html_suffix}#more""#);

    let artists_truncation = Truncation::Truncate {
        max_chars: 40,
        others_link_attributes
    };

    let artists = list_track_artists(
        build,
        index_suffix,
        root_prefix,
        site,
        artists_truncation,
        track
    );

    let track_title_escaped = html_escape_outside_attribute(&track.title);
    let cover = track_cover_image_tiny_decorative(
        multitrack,
        root_prefix,
        track,
        track_link,
        track_prefix
    );

    format!(r#"
        <div class="release_compact">
            {cover}
            <div>
                <div style="font-size: 1.17rem;">
                    <a href="{track_link}">
                        {track_title_escaped}
                    </a>
                </div>
                <div class="artists" style="font-size: 1.14rem;">
                    {artists}
                </div>
            </div>
        </div>
    "#)
}

/// A button enriched with data attributes that client scripting can use
/// to copy the content (embed code or link) to clipboard and display success/failure state.
pub fn copy_button(
    content_key: &str,
    content_value: &str,
    label: &str
)-> String {
    let copy_icon = faircamp_icons::copy(None);

    formatdoc!(r#"
        <button data-{content_key}="{content_value}" data-copy>
            <span class="icon">{copy_icon}</span>
            <span>{label}</span>
        </button>
    "#)
}

/// link_attributes accepts a string like (for instance) "href="..." target="_blank""
fn cover_tile_image(
    cover: &Option<ProcCover>,
    link_attributes: &str,
    prefix: Prefix
) -> String {
    match cover {
        Some(cover) => {
            let alt;
            let aria_hidden;

            if let Some(description) = &cover.description {
                let description_escaped = html_escape_inside_attribute(description);
                alt = format!(r#"alt="{description_escaped}""#);
                aria_hidden = String::new();
            } else {
                alt = String::new();
                aria_hidden = String::from(r#"aria-hidden="true""#);
            }

            let ImgAttributes { src, srcset } = ImgAttributes::for_cover_up_to_320(
                cover,
                prefix
            );

            // TODO: Re-evaluate if the 'sizes' attribute still reflects
            // circumstances of the current layout
            format!(r#"
                <a {aria_hidden} {link_attributes}>
                    <img
                        {alt}
                        loading="lazy"
                        sizes="
                            (min-width: 60rem) 20rem,
                            (min-width: 30rem) calc((100vw - 4rem) * 0.333),
                            (min-width: 15rem) calc((100vw - 3rem) * 0.5),
                            calc(100vw - 2rem)
                        "
                        src="{src}"
                        srcset="{srcset}">
                </a>
            "#)
        }
        None => {
            // TODO: Implement cover-less tracks/releases (= css only cover "frame" or such)
            String::new()
        }
    }
}

pub fn download_entry(
    href: String,
    label: &str,
    size: u64
) -> String {
    formatdoc!(
        r#"
            <div class="download_entry">
                <a download href="{href}">
                    {label}
                </a>
                <span class="download_underline"></span>
                <span>{size}</span>
            </div>
        "#,
        size = format_bytes(size)
    )
}

/// Returns a tuple (button, modal), where button is the "Download" button
/// that goes into a multitrack/track header element, and modal is a hidden
/// modal containing the download links, initially hidden, that should be
/// appended to the bottom of the page.
pub fn external_downloads(
    download_links: &Vec<DownloadLink>,
    translations: &Translations
) -> (String, String) {
    let external_icon = faircamp_icons::external(&translations.external_link);

    let t_download = &translations.download;
    let button = formatdoc!(r##"
        <a href="#external_downloads">
            {external_icon}
            <span>{t_download}</span>
        </a>
    "##);

    let download_buttons = download_links
        .iter()
        .map(|download_link| {
            let label = download_link.label();
            let url = download_link.url();

            formatdoc!(r#"
                <a class="button emphasized" href="{url}" target="_blank">
                    {external_icon}
                    <span>{label}</span>
                </a>
            "#)
        })
        .collect::<Vec<_>>()
        .join("\n");

    let t_close = &translations.close;
    let modal = formatdoc!(r##"
        <div class="external_downloads" id="external_downloads">
            <div>
                {download_buttons}
                <a class="button" href="#">{t_close}</a>
            </div>
        </div>
    "##);

    (button, modal)
}

/// Returns a two-field tuple where the fields have the following use:
/// .0 => Intended to be directly copied via copy-to-clipboard
/// .1 => Intended to be rendered to the page, so people can copy it themselves.
/// The title parameter provides a text that indicates to screen-reader users
/// what to expect inside the iframe. See description at
/// https://developer.mozilla.org/en-US/docs/Web/HTML/Element/iframe#accessibility_concerns
pub fn embed_code(embed_url: &str, title: &str) -> (String, String) {
    let title_double_escaped = html_double_escape_inside_attribute(title);
    let title_escaped = html_escape_inside_attribute(title);

    let inline_style = "border: none; height: 49.6px; min-width: 480px;";

    let copy_code = html_escape_inside_attribute(
        &format!(r#"<iframe loading="lazy" src="{embed_url}" style="{inline_style}" title="{title_escaped}"></iframe>"#)
    );

    let display_code = formatdoc!(r#"
        <div class="embed_code_wrapper">
            <pre class="embed_code"><span class="embed_syntax_special">&lt;</span>iframe
            loading<span class="embed_syntax_special">=</span><span class="embed_syntax_value">"lazy"</span>
            src<span class="embed_syntax_special">=</span><span class="embed_syntax_value">"{embed_url}"</span>
            style<span class="embed_syntax_special">=</span><span class="embed_syntax_value">"{inline_style}"</span>
            title<span class="embed_syntax_special">=</span><span class="embed_syntax_value">"{title_double_escaped}"</span><span class="embed_syntax_special">&gt;</span>
        <span class="embed_syntax_special">&lt;/</span>iframe<span class="embed_syntax_special">&gt;</span></pre>
        </div>
    "#);

    (copy_code, display_code)
}

/// Generic link with icon as we render it in the "actions" section on various pages
pub fn link_action(
    link: &Link,
    translations: &Translations
) -> String {
    let e_label = html_escape_outside_attribute(link.label());
    let target = &link.target;

    if link.anchor {
        let more_icon = faircamp_icons::more(None);
        format!(r#"<a href="{target}">{more_icon} {e_label}</a>"#)
    } else {
        // Technically the label "External link" is not 100% accurate, as this
        // might also be a full link pointing to _this_ site itself.
        let external_icon = faircamp_icons::external(&translations.external_link);
        format!(r#" <a href="{target}" target="_blank">{external_icon} <span>{e_label}</span></a>"#)
    }
}

/// Render the artists of a multitrack release in the style of "Alice, Bob",
/// where each(Alice, Bob) can be a link too, depending on the multitrack
/// release and site.
pub fn list_multitrack_artists(
    build: &Build,
    index_suffix: IndexSuffix,
    multitrack: &ProcMultitrack,
    root_prefix: RootPrefix,
    site: &ProcSite,
    truncation: Truncation
) -> TruncatedList {
    let mut artists_sorted = multitrack.artists
        .iter()
        .map(|artist| get_public_artist(site, artist))
        .collect::<Vec<ArtistLookup>>();

    // Sort so a potential artist associated with the homepage comes first
    artists_sorted.sort_by(|artist_a, artist_b| {
        if artist_a.homepage() {
            Ordering::Less
        } else if artist_b.homepage() {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    });

    let truncatable_items = artists_sorted
        .iter()
        .map(|artist| {
            let name_length = artist.name().chars().count();
            let name_escaped = html_escape_outside_attribute(artist.name());

            let name_markup = if artist.public() {
                if let Some(link) = &artist.external_page() {
                    // Linked to external page
                    format!(r#"<a href="{link}" target="_blank">{name_escaped}</a>"#)
                } else if artist.homepage() {
                    // Linked to homepage
                    format!(r#"<a href="{root_prefix}.{index_suffix}">{name_escaped}</a>"#)
                } else {
                    // Linked to permalink
                    let permalink = artist.permalink().unwrap();
                    format!(r#"<a href="{root_prefix}{permalink}{index_suffix}">{name_escaped}</a>"#)
                }
            } else {
                // Plain, unlinked representation
                name_escaped
            };

            TruncatableMarkup {
                name_length,
                name_markup
            }
        })
        .collect::<Vec<_>>();

    truncate_artist_list(
        build,
        truncatable_items,
        truncation
    )
}

/// Render the artists of a track in the style of "Alice, Bob", where each
/// (Alice, Bob) can be a link too, depending on the track and catalog.
/// In *label mode*, all artists of a track are shown and linked to their
/// artist page, if they have one. In *artist mode*, only the catalog artist
/// is ever linked (to the site's homepage in this case). The catalog artist
/// is always sorted first.
pub fn list_track_artists(
    build: &Build,
    index_suffix: IndexSuffix,
    root_prefix: RootPrefix,
    site: &ProcSite,
    truncation: Truncation,
    track: &ProcTrack
) -> TruncatedList {
    let mut track_artists_sorted = track.artists
        .iter()
        .map(|artist| get_public_artist(site, artist))
        .collect::<Vec<ArtistLookup>>();

    // Sort so a potential artist with the singular index page association comes first
    track_artists_sorted.sort_by(|artist_a, artist_b| {
        if artist_a.homepage() {
            Ordering::Less
        } else if artist_b.homepage() {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    });

    let truncatable_items = track_artists_sorted
        .iter()
        .map(|artist| {
            let name_length = artist.name().chars().count();
            let name_escaped = html_escape_outside_attribute(artist.name());

            let name_markup = if artist.public() {
                if let Some(link) = &artist.external_page() {
                    // Linked to external page
                    format!(r#"<a href="{link}" target="_blank">{name_escaped}</a>"#)
                } else if artist.homepage() {
                    // Linked to homepage
                    format!(r#"<a href="{root_prefix}.{index_suffix}">{name_escaped}</a>"#)
                } else {
                    // Linked to permalink
                    let permalink = artist.permalink().unwrap();
                    format!(r#"<a href="{root_prefix}{permalink}{index_suffix}">{name_escaped}</a>"#)
                }
            } else {
                // Plain, unlinked representation
                name_escaped
            };

            TruncatableMarkup {
                name_length,
                name_markup
            }
        })
        .collect::<Vec<_>>();

    truncate_artist_list(
        build,
        truncatable_items,
        truncation
    )
}

/// Used on multitrack/tracks pages to display a large-size cover for the release
pub fn multitrack_cover_image(
    multitrack: &ProcMultitrack,
    multitrack_prefix: MultitrackPrefix,
    translations: &Translations
) -> String {
    match &multitrack.cover {
        Some(cover_image) => {
            let alt;
            let aria_hidden;

            if let Some(description) = &cover_image.description {
                let description_escaped = html_escape_inside_attribute(description);
                alt = format!(r#"alt="{description_escaped}""#);
                aria_hidden = String::new();
            } else {
                alt = String::new();
                aria_hidden = String::from(r#"aria-hidden="true""#);
            }

            let ImgAttributes {
                src: thumb_src,
                srcset: thumb_srcset
            } = ImgAttributes::for_cover_up_to_480(
                cover_image,
                multitrack_prefix.into_prefix()
            );

            let ImgAttributes {
                src: overlay_src,
                srcset: overlay_srcset
            } = ImgAttributes::for_cover_up_to_1280(
                cover_image,
                multitrack_prefix.into_prefix()
            );

            let largest_edge_size = cover_image.largest().edge_size;

            let t_close = &translations.close;
            formatdoc!(r#"
                <a {aria_hidden} class="image" href="{thumb_src}" target="_blank">
                    <img
                        {alt}
                        sizes="(min-width: 20rem) 20rem, calc(100vw - 2rem)"
                        src="{thumb_src}"
                        srcset="{thumb_srcset}">
                </a>
                <dialog id="overlay">
                    <form method="dialog">
                        <button aria-label="{t_close}"></button>
                    </form>
                    <img
                        {alt}
                        height="{largest_edge_size}"
                        loading="lazy"
                        sizes="calc(100vmin - 4rem)"
                        src="{overlay_src}"
                        srcset="{overlay_srcset}"
                        width="{largest_edge_size}">
                </dialog>
                <script>
                    const overlay = document.querySelector('dialog#overlay');
                    const thumbnailButton = document.querySelector('a.image');

                    overlay.addEventListener('click', () => {{
                        overlay.close();
                    }});

                    thumbnailButton.addEventListener('click', event => {{
                        overlay.showModal();
                        event.preventDefault();
                    }});
                </script>
            "#)
        }
        None => {
            // TODO: Implement cover-less tracks/multitracks (= css only cover "frame" or such)
            String::new()
        }
    }
}

/// Note that this currently is only called/used for releases without an
/// external page configured, which is why we unconditionally use no
/// target="_blank" attribute here
pub fn multitrack_cover_image_tiny_decorative(
    multitrack: &ProcMultitrack,
    multitrack_link: &str,
    multitrack_prefix: MultitrackPrefix
) -> String {
    let image = match &multitrack.cover {
        Some(cover_image) => {
            let target_filename = cover_image_160_target_filename(cover_image);
            format!(r#"<img loading="lazy" src="{multitrack_prefix}{target_filename}">"#)
        }
        None => {
            // TODO: Implement cover-less tracks/multitracks (= css only cover "frame" or such)
            String::new()
        }
    };

    formatdoc!(r#"
        <a aria-hidden="true" href="{multitrack_link}" tabindex="-1">
            {image}
        </a>
    "#)
}

/// These are rendered alongside the release player and provide prepared and
/// translated icons for the client side script to use.
pub fn player_icon_templates(translations: &Translations) -> String {
    let template = |id, icon| format!(r#"<template id="{id}">{icon}</template>"#);

    let templates = vec![
        template("loading_icon", faircamp_icons::loading(&translations.loading)),
        template("pause_icon", faircamp_icons::pause(&translations.pause)),
        template("play_icon", faircamp_icons::play(&translations.play))
    ];

    templates.join("")
}

pub fn releases(
    build: &Build,
    index_suffix: IndexSuffix,
    root_prefix: RootPrefix,
    releases_presorted: &[&ProcRelease],
    site: &ProcSite
) -> String {
    releases_presorted
        .iter()
        .map(|release| {
            match release {
                ProcRelease::Multitrack(multitrack) => {
                    let multitrack_permalink = &multitrack.permalink;

                    let multitrack_link_attributes = if let Some(url) = &multitrack.external_page {
                        format!(r#"href="{url}" target="_blank""#)
                    } else {
                        let local_url = if multitrack.homepage {
                            let index_html_suffix = index_html_suffix(site);
                            format!("{root_prefix}{index_html_suffix}")
                        } else {
                            format!("{root_prefix}{multitrack_permalink}{index_suffix}")
                        };

                        format!(r#"href="{local_url}""#)
                    };

                    let artists = if site.artist_attribution {
                        let others_link_attributes = if let Some(url) = &multitrack.external_page {
                            format!(r#"href="{url}" target="_blank""#)
                        } else {
                            let local_url = if multitrack.homepage {
                                let index_html_suffix = index_html_suffix(site);
                                format!("{root_prefix}{index_html_suffix}")
                            } else {
                                format!("{root_prefix}{multitrack_permalink}{index_suffix}")
                            };

                            format!(r#"href="{local_url}#more""#)
                        };

                        let artists_truncation = Truncation::Truncate {
                            max_chars: 40,
                            others_link_attributes
                        };

                        let list = list_multitrack_artists(
                            build,
                            index_suffix,
                            multitrack,
                            root_prefix,
                            site,
                            artists_truncation
                        );

                        format!(r#"<div class="release_artists">{list}</div>"#)
                    } else {
                        String::new()
                    };

                    let multitrack_prefix = format!("{root_prefix}{multitrack_permalink}/");

                    let cover = cover_tile_image(
                        &multitrack.cover,
                        &multitrack_link_attributes,
                        Prefix::new(&multitrack_prefix)
                    );

                    let title_escaped = html_escape_outside_attribute(&multitrack.title);

                    formatdoc!(r#"
                        <div class="release">
                            {cover}
                            <a {multitrack_link_attributes}>{title_escaped}</a>
                            {artists}
                        </div>
                    "#)
                }
                ProcRelease::Track(track) => {
                    let track_permalink = &track.permalink;

                    let track_link_attributes = if let Some(url) = &track.external_page {
                        format!(r#"href="{url}" target="_blank""#)
                    } else {
                        let local_url = if track.homepage {
                            let index_html_suffix = index_html_suffix(site);
                            format!("{root_prefix}{index_html_suffix}")
                        } else {
                            format!("{root_prefix}{track_permalink}{index_suffix}")
                        };

                        format!(r#"href="{local_url}""#)
                    };

                    let artists = if site.artist_attribution {
                        let others_link_attributes = if let Some(url) = &track.external_page {
                            format!(r#"href="{url}" target="_blank""#)
                        } else {
                            let local_url = if track.homepage {
                                let index_html_suffix = index_html_suffix(site);
                                format!("{root_prefix}{index_html_suffix}")
                            } else {
                                format!("{root_prefix}{track_permalink}{index_suffix}")
                            };

                            format!(r#"href="{local_url}#more""#)
                        };

                        let artists_truncation = Truncation::Truncate {
                            max_chars: 40,
                            others_link_attributes
                        };

                        let list = list_track_artists(
                            build,
                            index_suffix,
                            root_prefix,
                            site,
                            artists_truncation,
                            &track
                        );

                        format!(r#"<div class="track_artists">{list}</div>"#)
                    } else {
                        String::new()
                    };

                    let track_prefix = format!("{root_prefix}{track_permalink}/");

                    let cover = cover_tile_image(
                        &track.cover,
                        &track_link_attributes,
                        Prefix::new(&track_prefix)
                    );

                    let title_escaped = html_escape_outside_attribute(&track.title);

                    formatdoc!(r#"
                        <div class="release">
                            {cover}
                            <a {track_link_attributes}>{title_escaped}</a>
                            {artists}
                        </div>
                    "#)
                }
            }

        })
        .collect::<Vec<String>>()
        .join("\n")
}

/// Used on track pages to display a large-size cover for the track
pub fn track_cover_image(
    cover: &ProcCover,
    track_prefix: TrackPrefix,
    translations: &Translations
) -> String {
    let alt;
    let aria_hidden;

    if let Some(description) = &cover.description {
        let description_escaped = html_escape_inside_attribute(description);
        alt = format!(r#"alt="{description_escaped}""#);
        aria_hidden = String::new();
    } else {
        alt = String::new();
        aria_hidden = String::from(r#"aria-hidden="true""#);
    }

    let ImgAttributes {
        src: thumb_src,
        srcset: thumb_srcset
    } = ImgAttributes::for_cover_up_to_480(
        cover,
        track_prefix.into_prefix()
    );

    let ImgAttributes {
        src: overlay_src,
        srcset: overlay_srcset
    } = ImgAttributes::for_cover_up_to_1280(
        cover,
        track_prefix.into_prefix()
    );

    let largest_edge_size = cover.largest().edge_size;

    let t_close = &translations.close;

    formatdoc!(r#"
        <a {aria_hidden} class="image" href="{thumb_src}" target="_blank">
            <img
                {alt}
                sizes="(min-width: 20rem) 20rem, calc(100vw - 2rem)"
                src="{thumb_src}"
                srcset="{thumb_srcset}">
        </a>
        <dialog id="overlay">
            <form method="dialog">
                <button aria-label="{t_close}"></button>
            </form>
            <img
                {alt}
                height="{largest_edge_size}"
                loading="lazy"
                sizes="calc(100vmin - 4rem)"
                src="{overlay_src}"
                srcset="{overlay_srcset}"
                width="{largest_edge_size}">
        </dialog>
        <script>
            const overlay = document.querySelector('dialog#overlay');
            const thumbnailButton = document.querySelector('a.image');

            overlay.addEventListener('click', () => {{
                overlay.close();
            }});

            thumbnailButton.addEventListener('click', event => {{
                overlay.showModal();
                event.preventDefault();
            }});
        </script>
    "#)
}

/// Note that this currently is only called/used for tracks without an
/// external page configured, which is why we unconditionally use no
/// target="_blank" attribute here
pub fn track_cover_image_tiny_decorative(
    multitrack: Option<&ProcMultitrack>,
    root_prefix: RootPrefix,
    track: &ProcTrack,
    track_link: &str,
    track_prefix: TrackPrefix
) -> String {
    let image = if let Some(cover_image) = &track.cover {
        let target_filename = cover_image_160_target_filename(cover_image);
        format!(r#"<img loading="lazy" src="{track_prefix}{target_filename}">"#)
    } else if let Some(multitrack) = multitrack {
        if let Some(cover_image) = &multitrack.cover {
            let multitrack_permalink = &multitrack.permalink;
            let target_filename = cover_image_160_target_filename(cover_image);
            let src = format!("{root_prefix}{multitrack_permalink}/{target_filename}");

            format!(r#"<img loading="lazy" src="{src}">"#)
        } else {
            String::new()
        }
    } else {
        // TODO: Do we want procedural track covers? (would be used here e.g.)
        // TODO: Implement cover-less tracks/multitracks (= css only cover "frame" or such)
        String::new()
    };

    formatdoc!(r#"
        <a aria-hidden="true" href="{track_link}" tabindex="-1">
            {image}
        </a>
    "#)
}

/// Pass in a Vec holding items containing the char count and plain name or
/// link to an artist each, alongside truncation settings. The list then gets
/// truncated (if needed) and joined with ", ".
pub fn truncate_artist_list(
    build: &Build,
    truncatable_items: Vec<TruncatableMarkup>,
    truncation: Truncation
) -> TruncatedList {
    if truncatable_items.len() > 2 &&
        let Truncation::Truncate { max_chars, others_link_attributes } = truncation
    {
        let name_chars: usize = truncatable_items.iter().map(|item| item.name_length).sum();
        let separator_chars = (truncatable_items.len() - 1) * 2; // All separating ", " between the artists

        if name_chars + separator_chars > max_chars {
            // Here we have more than two artists, we have a char limit,
            // and we cannot fit all artists within the limit, thus
            // we truncate the list: We show at least one artist, then as many
            // additional ones as fit, e.g. "[artist],[artist] and
            // more"

            // TODO: Potentially introduce an additional "importance" property
            // and sort artists based on that before we truncate. This could
            // be used to ensure that an artist that is associated with most
            // tracks is more likely to be shown, while an artist that is
            // only featured on a single track is more likely to be included
            // in the "and others" summarization.

            let mut chars_used = 0;
            let truncated_items = truncatable_items
                .into_iter()
                .filter(|item| {
                    if chars_used == 0 {
                        chars_used += item.name_length;
                        return true;
                    }

                    chars_used += item.name_length;
                    chars_used < max_chars
                });

            let r_items = truncated_items
                .into_iter()
                .map(|item| item.name_markup).collect::<Vec<String>>()
                .join(", ");

            let html = build.locale.translations.xxx_and_others(&r_items, &others_link_attributes);

            return TruncatedList {
                html,
                truncated: true
            };
        }
    }

    let html = truncatable_items
        .into_iter()
        .map(|item| item.name_markup).collect::<Vec<String>>()
        .join(", ");

    TruncatedList {
        html,
        truncated: false
    }
}

pub fn unlisted_badge(build: &Build) -> String {
    let t_unlisted = &build.locale.translations.unlisted;
    format!(r#"<span class="unlisted">{t_unlisted}</span>"#)
}

/// Markup for volume controls as used/shared by the release, track and
/// embedded players
pub fn volume_controls(translations: &Translations) -> String {
    let volume_icon = faircamp_icons::VOLUME;
    let t_volume = &translations.volume;

    formatdoc!(r#"
        <div class="volume">
            <button>
                {volume_icon}
            </button>
            <span class="slider">
                <input aria-label="{t_volume}" aria-valuetext="" autocomplete="off" max="1" min="0" step="any" type="range" value="1">
                <svg width="3em" height=".75em" version="1.1" viewBox="0 0 600 150" xmlns="http://www.w3.org/2000/svg">
                    <defs>
                        <linearGradient id="gradient_level">
                            <stop offset="0.999"></stop>
                            <stop offset="1"></stop>
                        </linearGradient>
                        <linearGradient id="gradient_level_decrease">
                            <stop offset="0"></stop>
                            <stop offset="0.0001"></stop>
                        </linearGradient>
                        <linearGradient id="gradient_level_increase">
                            <stop offset="0"></stop>
                            <stop offset="0.0001"></stop>
                        </linearGradient>
                    </defs>
                    <path class="base" d="M0,140H600V10Z"/>
                    <path class="level_increase" d="M0,150H600V10Z" fill="url(#gradient_level_increase)"/>
                    <path d="M0,150H600V10Z" fill="url(#gradient_level)"/>
                    <path class="level_decrease" d="M0,150H600V10Z" fill="url(#gradient_level_decrease)"/>
                </svg>
            </span>
        </div>
    "#)
}

pub fn waveform(peaks: &[u8]) -> String {
    let peaks_base64 = peaks
        .iter()
        .map(|peak| {
            // Scale range from 0-255 to 0-63
            let peak64 = peak / 4;

            let base64 = match peak64 {
                0..=25 => (peak64 + 65) as char, // shift to 65-90 (A-Z)
                26..=51 => (peak64 + 71) as char, // shift to 97-122 (a-z)
                52..=61 => (peak64 - 4) as char, // shift to 48-57 (0-9)
                62 => '+', // map to 43 (+)
                63.. => '/', // map to 48 (/)
            };

            base64.to_string()
        })
        .collect::<Vec<String>>()
        .join("");

    formatdoc!(r#"
        <svg data-peaks="{peaks_base64}">
            <path class="seek"/>
            <path class="playback"/>
            <path class="base"/>
        </svg>
    "#)
}
