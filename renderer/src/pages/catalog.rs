// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_core::{
    ProcCatalog,
    ProcSite,
    SiteUrl
};
use faircamp_util::html_escape_outside_attribute;

use crate::M3U_PLAYLIST_FILENAME;
use crate::{
    Build,
    CatalogPrefix,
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
    releases
};

pub fn catalog_html(
    build: &Build,
    catalog: &ProcCatalog,
    catalog_prefix: CatalogPrefix,
    root_prefix: RootPrefix,
    site: &ProcSite
) -> String {
    let index_suffix = index_suffix(site);
    let translations = &build.locale.translations;

    let mut layout = Layout::new();

    let title_escaped = html_escape_outside_attribute(&catalog.title);

    let mut actions = Vec::new();

    let r_more = match &catalog.more {
        Some(html_and_stripped) => {
            let more = &html_and_stripped.html;
            let more_icon = faircamp_icons::more(Some(&translations.more));
            let more_label = match &catalog.more_label {
                Some(label) => label,
                None => *translations.more
            };
            let more_link = format!(r##"
                <a class="more" href="#more">
                    {more_icon} {more_label}
                </a>
            "##);

            actions.push(more_link);

            format!(r#"
                <a class="scroll_target" id="more"></a>
                <div class="page">
                    <div class="page_center">
                        <div class="page_more">
                            <h1>{title_escaped}</h1>
                            <div class="text">{more}</div>
                        </div>
                    </div>
                </div>
            "#)
        }
        None => String::new()
    };


    if catalog.copy_link {
        layout.add_clipboard_script();

        let (content_key, content_value) = match &site.base_url {
            Some(base_url) => {
                let catalog_url = if catalog.homepage {
                    index_url(base_url, site)
                } else {
                    page_index_url(
                        base_url,
                        &catalog.permalink,
                        site
                    )
                };

                ("content", catalog_url)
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
        if catalog.feeds.any_requested() {
            let t_subscribe = &translations.subscribe;
            let t_subscribe_permalink = &translations.subscribe_permalink;
            let feed_icon = faircamp_icons::feed(&translations.feed);

            let subscribe_link = format!(r#"
                <a href="{catalog_prefix}{t_subscribe_permalink}{index_suffix}">
                    {feed_icon}
                    <span>{t_subscribe}</span>
                </a>
            "#);

            actions.push(subscribe_link);
        }

        if catalog.m3u {
            let t_m3u_playlist = &translations.m3u_playlist;
            let stream_icon = faircamp_icons::STREAM;

            let m3u_playlist_link = formatdoc!(r#"
                <a href="{catalog_prefix}{M3U_PLAYLIST_FILENAME}">
                    {stream_icon}
                    <span>{t_m3u_playlist}</span>
                </a>
            "#);

            actions.push(m3u_playlist_link);
        }
    }

    for link in &catalog.links {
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

    let r_catalog_image = match &catalog.image {
        Some(proc_artist_image) => {
            artist_image(
                proc_artist_image,
                catalog_prefix.into_prefix()
            )
        }
        None => String::new()
    };

    let r_releases = releases(
        build,
        index_suffix,
        root_prefix,
        &site.public_releases_in_release_order(),
        site
    );

    let synopsis = match &catalog.synopsis {
        Some(synopsis) => {
            let synopsis_escaped = html_escape_outside_attribute(synopsis);
            formatdoc!(r#"<div class="synopsis">{synopsis_escaped}</div>"#)
        }
        None => String::new()
    };

    let body = formatdoc!(r#"
        <div class="page">
            <div class="page_split">
                {r_catalog_image}
                <div class="abstract">
                    <h1>{title_escaped}</h1>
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
    "#);

    if catalog.platform_integration.enabled() {
        // TODO: Implement content_embeds

        if let Some(base_url) = &site.base_url {
            let meta = catalog_opengraph_metadata(
                base_url,
                catalog,
                site
            );

            layout.add_opengraph_meta(meta);
        }
    }

    let related_feeds = RelatedFeeds::available(
        &catalog.feeds,
        catalog_prefix.into_prefix()
    );

    layout.render(
        &body,
        build,
        related_feeds,
        root_prefix,
        site,
        &catalog.theme,
        &catalog.title
    )
}

pub fn catalog_opengraph_metadata(
    base_url: &SiteUrl,
    catalog: &ProcCatalog,
    site: &ProcSite
) -> OpenGraphMeta {
    let catalog_url = if catalog.homepage {
        index_url(base_url, site)
    } else {
        page_index_url(
            base_url,
            &catalog.permalink,
            site
        )
    };

    let mut meta = OpenGraphMeta::new(catalog.title.clone(), catalog_url);

    if let Some(synopsis) = &catalog.synopsis {
        meta.description(synopsis);
    }

    if let Some(artist_image) = &catalog.image {
        let absolute_catalog_prefix = page_prefix(base_url, &catalog.permalink);
        let opengraph_image = artist_opengraph_image(artist_image, &absolute_catalog_prefix);

        meta.image(opengraph_image);

        if let Some(description) = &artist_image.description {
            meta.image_alt(description);
        }
    }

    meta
}
