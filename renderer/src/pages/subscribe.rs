// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_core::{
    ProcFeeds,
    ProcSite,
    ProcTheme,
    SiteUrl
};
use faircamp_translations::Translations;

use crate::{
    Build,
    Layout,
    Prefix,
    RelatedFeeds,
    RootPrefix
};
use crate::feeds;
use crate::paths::file_url;
use crate::widgets::copy_button;

pub fn feed_choice(
    base_url: &SiteUrl,
    filename: &str,
    icon: &str,
    label: &str,
    prefix: Option<Prefix>,
    translations: &Translations
) -> String {
    let filename = if let Some(prefix) = prefix {
        format!("{prefix}/{filename}")
    } else {
        filename.to_string()
    };

    let url = file_url(base_url, filename);
    let copy_button = copy_button("content", &url, &translations.copy_link);

    formatdoc!(r#"
        <div>
            <br><br>
            <div class="embed_split">
                <h2>
                    {icon} {label}
                </h2>
                {copy_button}
            </div>
            <br>
            <a href="{url}">
                {url}
            </a>
        </div>
    "#)
}

/// The subscription choices page, providing direct links to the feed files,
/// info about the feed types, copy buttons, etc.
pub fn subscribe_html(
    base_url: &SiteUrl,
    build: &Build,
    feeds: &ProcFeeds,
    prefix: Option<Prefix>,
    root_prefix: RootPrefix,
    site: &ProcSite,
    theme: &ProcTheme,
    title: &str
) -> String {
    let translations = &build.locale.translations;

    let mut layout = Layout::new();

    layout.add_clipboard_script();
    layout.no_indexing();

    let mut feed_choices = Vec::new();

    if feeds.atom {
        let r_feed_choice = feed_choice(
            base_url,
            feeds::ATOM_FILENAME,
            faircamp_icons::ATOM,
            "Atom",
            prefix,
            translations
        );

        feed_choices.push(r_feed_choice);
    }

    if feeds.media_rss {
        let r_feed_choice = feed_choice(
            base_url,
            feeds::MEDIA_RSS_FILENAME,
            &faircamp_icons::rss(None),
            "Media RSS",
            prefix,
            translations
        );

        feed_choices.push(r_feed_choice);
    }

    if feeds.plain_rss {
        let r_feed_choice = feed_choice(
            base_url,
            feeds::PLAIN_RSS_FILENAME,
            &faircamp_icons::rss(None),
            &translations.plain_rss,
            prefix,
            translations
        );

        feed_choices.push(r_feed_choice);
    }

    if feeds.podcast_rss {
        let r_feed_choice = feed_choice(
            base_url,
            feeds::PODCAST_RSS_FILENAME,
            &faircamp_icons::rss(None),
            "Podcast RSS",
            prefix,
            translations
        );

        feed_choices.push(r_feed_choice);
    }

    let feed_choices = feed_choices.join("\n");

    // TODO: Offer feed choice hints to visitors: What are the respective formats,
    //       which one should you pick and why, how do you subscribe to them, etc.

    let t_subscribe = &translations.subscribe;
    let body = formatdoc!(r#"
        <div class="page">
            <div class="page_center">
                <div style="max-width: 28rem;">
                    <h1>{t_subscribe}</h1>

                    {feed_choices}
                </div>
            </div>
        </div>
    "#);

    let page_title = format!("{t_subscribe} – {title}");

    layout.render(
        &body,
        build,
        RelatedFeeds::NotAvailable,
        root_prefix,
        site,
        theme,
        &page_title
    )
}
