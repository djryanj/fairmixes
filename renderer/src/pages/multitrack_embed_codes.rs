// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_core::{
    ProcMultitrack,
    ProcSite,
    SiteUrl
};
use faircamp_util::html_escape_outside_attribute;

use crate::{
    Build,
    Layout,
    RelatedFeeds,
    MultitrackPrefix,
    RootPrefix
};
use crate::paths::{
    index_suffix,
    page_index_url
};
use crate::widgets::{compact_release_identifier, copy_button, embed_code};

/// Renders the page that lets the visitor copy embed codes for the multitrack release.
pub fn multitrack_embed_codes_html(
    base_url: &SiteUrl,
    build: &Build,
    multitrack: &ProcMultitrack,
    site: &ProcSite
) -> String {
    let index_suffix = index_suffix(site);
    let multitrack_prefix = MultitrackPrefix::new("../");
    let root_prefix = RootPrefix::new("../../");
    let translations = &build.locale.translations;

    let mut layout = Layout::new();

    layout.add_clipboard_script();
    layout.no_indexing();

    let multitrack_link = if multitrack.homepage {
        format!("../..{index_suffix}")
    } else {
        format!("..{index_suffix}")
    };

    let r_compact_release_identifier = compact_release_identifier(
        build,
        index_suffix,
        multitrack,
        &multitrack_link,
        multitrack_prefix,
        root_prefix,
        site
    );

    let t_audio_player_widget_for_xxx =
        translations.audio_player_widget_for_xxx(&multitrack.title);

    let multitrack_permalink = &multitrack.permalink;

    let embed_url = page_index_url(base_url, format!("{multitrack_permalink}/embed"), site);

    let (embed_copy_code, embed_display_code) = embed_code(&embed_url, &t_audio_player_widget_for_xxx);

    let r_copy_button = copy_button("content", &embed_copy_code, &translations.copy);

    let t_embed = &translations.embed;
    let t_embed_entire_release = &translations.embed_entire_release;
    let body = formatdoc!(r#"
        <div class="page">
            <div class="page_center">
                <div>
                    <h1>{t_embed}</h1>
                    {r_compact_release_identifier}
                    <div style="margin-top: 2rem;">
                        <div class="embed_split">
                            <span>{t_embed_entire_release}</span>
                            {r_copy_button}
                        </div>
                        {embed_display_code}
                    </div>
                </div>
            </div>
        </div>
    "#);

    let multitrack_title = &multitrack.title;
    let multitrack_title_escaped = html_escape_outside_attribute(multitrack_title);

    layout.add_breadcrumb(format!(r#"<a href="{multitrack_link}">{multitrack_title_escaped}</a>"#));

    let page_title = format!("{t_embed} – {multitrack_title}");

    let related_feeds = RelatedFeeds::available(
        &multitrack.feeds,
        multitrack_prefix.into_prefix()
    );

    layout.render(
        &body,
        build,
        related_feeds,
        root_prefix,
        site,
        &multitrack.theme,
        &page_title
    )
}
