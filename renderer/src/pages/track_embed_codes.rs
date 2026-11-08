// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_core::{
    ProcMultitrack,
    ProcSite,
    ProcTrack,
    SiteUrl
};
use faircamp_util::html_escape_outside_attribute;

use crate::{
    Build,
    Layout,
    Prefix,
    RelatedFeeds,
    RootPrefix,
    TrackPrefix
};
use crate::paths::{
    index_suffix,
    page_index_url
};
use crate::widgets::{compact_track_identifier, copy_button, embed_code};

/// Renders the page that lets the visitor copy embed codes for the track.
pub fn track_embed_codes_html(
    base_url: &SiteUrl,
    build: &Build,
    multitrack: Option<&ProcMultitrack>,
    site: &ProcSite,
    track: &ProcTrack
) -> String {
    let index_suffix = index_suffix(site);
    let root_prefix = RootPrefix::new("../../");
    let track_prefix = TrackPrefix::new("../");
    let translations = &build.locale.translations;

    let mut layout = Layout::new();

    layout.add_clipboard_script();
    layout.no_indexing();

    let track_link = if track.homepage {
        format!("../..{index_suffix}")
    } else {
        format!("..{index_suffix}")
    };

    let r_compact_track_identifier = compact_track_identifier(
        build,
        index_suffix,
        multitrack,
        root_prefix,
        site,
        track,
        &track_link,
        track_prefix
    );

    let track_title = &track.title;

    let t_audio_player_widget_for_xxx =
        translations.audio_player_widget_for_xxx(&track_title);

    let track_permalink = &track.permalink;
    let embed_url = page_index_url(base_url, format!("{track_permalink}/embed"), site);

    let (embed_copy_code, embed_display_code) = embed_code(&embed_url, &t_audio_player_widget_for_xxx);

    let r_copy_button = copy_button("content", &embed_copy_code, &translations.copy);

    let track_number = track.number
        .as_ref()
        .and_then(|number| number.display.as_deref())
        .map(|display_number| {
            format!(r#"<span class="number">{display_number}</span>"#)
        })
        .unwrap_or_else(|| String::new());

    let track_title_escaped = html_escape_outside_attribute(&track_title);

    let t_embed = &translations.embed;
    let body = formatdoc!(r#"
        <div class="page">
            <div class="page_center">
                <div>
                    <h1>{t_embed}</h1>
                    {r_compact_track_identifier}
                    <div class="embed_split" style="margin-top: 2rem; position: relative;">
                        <div>
                            {track_number}
                            <span>{track_title_escaped}</span>
                        </div>
                        {r_copy_button}
                    </div>
                    {embed_display_code}
                </div>
            </div>
        </div>
    "#);

    if let Some(multitrack) = multitrack {
        let multitrack_permalink = &multitrack.permalink;
        let multitrack_link = format!("{root_prefix}{multitrack_permalink}{index_suffix}");
        let multitrack_title_escaped = html_escape_outside_attribute(&multitrack.title);
        layout.add_breadcrumb(format!(r#"<a href="{multitrack_link}">{multitrack_title_escaped}</a>"#));
    }

    let page_title = format!("{t_embed} – {track_title}");

    let render = |related_feeds| {
        layout.render(
            &body,
            build,
            related_feeds,
            root_prefix,
            site,
            &track.theme,
            &page_title
        )
    };

    if let Some(multitrack) = multitrack {
        let multitrack_permalink = &multitrack.permalink;
        let multitrack_prefix = format!("{root_prefix}{multitrack_permalink}/");
        let related_feeds = RelatedFeeds::available(
            &multitrack.feeds,
            Prefix::new(&multitrack_prefix)
        );

        render(related_feeds)
    } else {
        render(RelatedFeeds::NotAvailable)
    }
}
