// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_core::{
    ProcArtist,
    ProcSite,
    SiteUrl
};
use faircamp_util::html_escape_outside_attribute;

use crate::M3U_PLAYLIST_FILENAME;
use crate::{
    ArtistPrefix,
    Build,
    Layout,
    OpenGraphMeta,
    RelatedFeeds,
    RootPrefix
};
use crate::artist_opengraph_image;
use crate::paths::{
    index_suffix,
    index_url,
    page_index_url,
    page_prefix
};
use crate::widgets::{
    artist_image,
    copy_button,
    link_action,
    releases,
    unlisted_badge
};

pub fn artist_html(
    artist: &ProcArtist,
    artist_prefix: ArtistPrefix,
    build: &Build,
    root_prefix: RootPrefix,
    site: &ProcSite
) -> String {
    let index_suffix = index_suffix(site);
    let translations = &build.locale.translations;

    let mut layout = Layout::new();

    let artist_name_escaped = html_escape_outside_attribute(&artist.name);

    let mut actions = Vec::new();

    let r_more = match &artist.more {
        Some(html_and_stripped) => {
            let more_icon = faircamp_icons::more(Some(&translations.more));
            let more_label = match &artist.more_label {
                Some(label) => label,
                None => *translations.more
            };
            let more_link = format!(r##"
                <a class="more" href="#more">
                    {more_icon} {more_label}
                </a>
            "##);

            actions.push(more_link);

            let artist_text = &html_and_stripped.html;
            formatdoc!(r#"
                <a class="scroll_target" id="more"></a>
                <div class="page">
                    <div class="page_center">
                        <div class="page_more">
                            <h1>{artist_name_escaped}</h1>
                            <div class="text">{artist_text}</div>
                        </div>
                    </div>
                </div>
            "#)
        }
        None => String::new()
    };

    if artist.copy_link {
        layout.add_clipboard_script();

        let (content_key, content_value) = match &site.base_url {
            Some(base_url) => {
                let artist_url = if artist.homepage {
                    index_url(base_url, site)
                } else {
                    page_index_url(
                        base_url,
                        &artist.permalink,
                        site
                    )
                };

                ("content", artist_url)
            }
            None => ("dynamic-url", String::new())
        };

        let r_copy_link = copy_button(
            content_key,
            &content_value,
            &translations.copy_link
        );

        actions.push(r_copy_link);
    }

    if site.base_url.is_some() {
        if artist.feeds.any_requested() {
            let t_subscribe = &translations.subscribe;
            let t_subscribe_permalink = &translations.subscribe_permalink;
            let feed_icon = faircamp_icons::feed(&translations.feed);

            let subscribe_link = format!(r#"
                <a href="{artist_prefix}{t_subscribe_permalink}{index_suffix}">
                    {feed_icon}
                    <span>{t_subscribe}</span>
                </a>
            "#);

            actions.push(subscribe_link);
        }

        if artist.m3u {
            let t_m3u_playlist = &translations.m3u_playlist;
            let stream_icon = faircamp_icons::STREAM;

            let m3u_playlist_link = formatdoc!(r#"
                <a href="{artist_prefix}{M3U_PLAYLIST_FILENAME}">
                    {stream_icon}
                    <span>{t_m3u_playlist}</span>
                </a>
            "#);

            actions.push(m3u_playlist_link);
        }
    }

    for link in &artist.links {
        let r_link = link_action(link, translations);
        actions.push(r_link);
    }

    let r_actions = if actions.is_empty() {
        String::new()
    } else {
        let joined = actions.join("");

        formatdoc!(r#"
            <div class="actions">
                {joined}
            </div>
        "#)
    };

    let r_artist_image = match &artist.image {
        Some(proc_artist_image) => {
            artist_image(
                proc_artist_image,
                artist_prefix.into_prefix()
            )
        }
        None => String::new()
    };

    let name_unlisted = if artist.unlisted() {
        format!("{artist_name_escaped} {}", unlisted_badge(build))
    } else {
        artist_name_escaped.clone()
    };

    let r_releases = releases(
        build,
        index_suffix,
        root_prefix,
        &site.public_releases_for_artist_in_release_order(artist),
        site
    );

    let synopsis = match &artist.synopsis {
        Some(synopsis) => {
            let synopsis_escaped = html_escape_outside_attribute(synopsis);
            formatdoc!(r#"<div class="synopsis">{synopsis_escaped}</div>"#)
        }
        None => String::new()
    };

    let body = formatdoc!(r##"
        <div class="page">
            <div class="page_split">
                {r_artist_image}
                <div class="abstract">
                    <h1>{name_unlisted}</h1>
                    {synopsis}
                    {r_actions}
                </div>
            </div>
        </div>
        <div class="page">
            <div class="page_grid">
                <div>
                    {r_releases}
                </div>
            </div>
        </div>
        {r_more}
    "##);

    if artist.unlisted() {
        layout.no_indexing();
    }

    if artist.platform_integration.enabled() {
        // TODO: Implement content_embeds

        if let Some(base_url) = &site.base_url {
            let meta = artist_opengraph_metadata(
                artist,
                base_url,
                site
            );

            layout.add_opengraph_meta(meta);
        }
    }

    let related_feeds = RelatedFeeds::available(
        &artist.feeds,
        artist_prefix.into_prefix()
    );

    layout.render(
        &body,
        build,
        related_feeds,
        root_prefix,
        site,
        &artist.theme,
        &artist.name
    )
}

pub fn artist_opengraph_metadata(
    artist: &ProcArtist,
    base_url: &SiteUrl,
    site: &ProcSite
) -> OpenGraphMeta {
    let artist_url = if artist.homepage {
        index_url(base_url, site)
    } else {
        page_index_url(
            base_url,
            &artist.permalink,
            site
        )
    };

    let mut meta = OpenGraphMeta::new(artist.name.clone(), artist_url);

    if let Some(synopsis) = &artist.synopsis {
        meta.description(synopsis);
    }

    if let Some(artist_image) = &artist.image {
        let absolute_artist_prefix = page_prefix(base_url, &artist.permalink);
        let opengraph_image = artist_opengraph_image(artist_image, &absolute_artist_prefix);

        meta.image(opengraph_image);

        if let Some(description) = &artist_image.description {
            meta.image_alt(description);
        }
    }

    meta
}
