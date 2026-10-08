// SPDX-FileCopyrightText: 2023-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_util::html_escape_outside_attribute;
use faircamp_version::VERSION_ADAPTIVE_PATCH;

use crate::{
    Docs,
    OutlineItem,
    Page,
    Section
};

pub const CLIPBOARD_JS_HASH: &str = env!("FAIRCAMP_CLIPBOARD_JS_HASH");
pub const FAVICON_DARK_PNG_HASH: &str = env!("FAIRCAMP_FAVICON_DARK_PNG_HASH");
pub const FAVICON_LIGHT_PNG_HASH: &str = env!("FAIRCAMP_FAVICON_LIGHT_PNG_HASH");
pub const FAVICON_SVG_HASH: &str = env!("FAIRCAMP_FAVICON_SVG_HASH");
pub const DOCS_CSS_HASH: &str = env!("FAIRCAMP_DOCS_CSS_HASH");

pub fn layout(
    body: &str,
    docs: &Docs,
    page: &Page,
    root_prefix: &str,
    search_js_hash: &str,
    section: Option<&Section>
) -> String {
    let index_suffix = docs.index_suffix();

    let title = &page.content.title;

    let page_nav = if page.content.outline.is_empty() {
        String::new()
    } else {
        let links = page.content.outline
            .iter()
            .map(|outline_item| {
                let link;

                match outline_item {
                    OutlineItem::Heading { id, level, title } => {
                        let style = if *level > 1 {
                            let offset = level - 1;

                            format!(r#"style="margin-left: {offset}rem;""#)
                        } else {
                            String::new()
                        };

                        link = format!(r##"<a href="#{id}" {style}>{title}</a>"##);
                    }
                    OutlineItem::PageTitle { id, title } => {
                        link = format!(r##"<a href="#{id}">{title}</a>"##);
                    }
                    OutlineItem::Setting { heading_level, id, key, .. } => {
                        let style = if *heading_level > 1 {
                            let offset = heading_level - 1;

                            format!(r#"style="margin-left: {offset}rem;""#)
                        } else {
                            String::new()
                        };

                        link = format!(r##"<a class="setting" href="#{id}" {style}>{key}</a>"##);
                    }
                }

                format!("<div>{link}</div>")
            })
            .collect::<Vec<_>>()
            .join("\n");

        formatdoc!(r##"
            <nav aria-labelledby="page_nav_header" class="page_nav" id="page_nav">
                <div class="page_nav_inner">
                    <a class="close_page_nav" href="#">✕</a>
                    <h2 id="page_nav_header">On this page</h2>
                    {links}
                </div>
            </nav>
        "##)
    };

    let copy_icon = faircamp_icons::copy(Some("Copy"));
    let failed_icon = faircamp_icons::failure("Failed");
    let success_icon = faircamp_icons::success("Copied");

    let pages = match &section {
        Some(section) => {
            section.pages
                .iter()
                .map(|iterated_page| {
                    let active = if iterated_page == page { r#"class="active" "# } else { "" };
                    let slug = &iterated_page.slug;
                    let title = &iterated_page.content.title;
                    let title_escaped = html_escape_outside_attribute(title);

                    format!(r#"<a {active}href="../{slug}/{index_suffix}">{title_escaped}</a>"#)
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
        None => String::new()
    };

    let sections = docs.sections
        .iter()
        .map(|iterated_section| {
            let active = if section.is_some_and(|section| section == iterated_section) {
                r#"class="active" "#
            } else {
                ""
            };

            let slug = &iterated_section.slug;
            let title = &iterated_section.title;

            let first_page_slug = &iterated_section.pages[0].slug;

            format!(r#"<a {active}href="{root_prefix}{slug}/{first_page_slug}/{index_suffix}">{title}</a>"#)
        })
        .collect::<Vec<_>>()
        .join("\n");

    formatdoc!(r##"
        <!doctype html>
        <html lang="en">
            <head>
                <title>{title}</title>
                <meta charset="utf-8">
                <meta name="description" content="{title}">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <link href="{root_prefix}favicon.svg?{FAVICON_SVG_HASH}" rel="icon" type="image/svg+xml">
                <link href="{root_prefix}favicon_light.png?{FAVICON_LIGHT_PNG_HASH}" rel="icon" type="image/png" media="(prefers-color-scheme: light)">
                <link href="{root_prefix}favicon_dark.png?{FAVICON_DARK_PNG_HASH}" rel="icon" type="image/png"  media="(prefers-color-scheme: dark)">
                <link href="{root_prefix}docs.css?{DOCS_CSS_HASH}" rel="stylesheet">
                <script defer src="{root_prefix}clipboard.js?{CLIPBOARD_JS_HASH}" rel="stylesheet"></script>
                <script defer src="{root_prefix}search.js?{search_js_hash}" rel="stylesheet"></script>
            </head>
            <body>
                <script>document.body.classList.add('js_enabled');</script>
                <header>
                    <a class="title" href="{root_prefix}{index_suffix}">
                        <svg aria-hidden="true" width="1em" height="1em" version="1.1" viewBox="0 0 64 64" xmlns="http://www.w3.org/2000/svg">
                            <path d="m39.881 40.829 1.2736-3.7326c0.16935-0.49631 0.51868-0.91106 0.97898-1.1623l7.6911-4.1982c0.41894-0.22868 0.44885-0.81906 0.05516-1.0889l-5.3773-3.6858c-0.40252-0.2759-0.58586-0.77665-0.45667-1.2472l0.83396-3.0375c0.10596-0.38594 0.5597-0.55363 0.89118-0.32937l10.551 7.1384c1.1285 0.76347 1.0472 2.4511-0.14947 3.1025l-15.839 8.6228c-0.2544 0.13848-0.54634-0.10768-0.4528-0.38181zm-21.56-0.71651-10.639-7.1649c-1.1304-0.76131-1.0532-2.4495 0.14204-3.1044l16.55-9.0683c0.24626-0.13493 0.52768 0.10884 0.42925 0.37183l-1.4747 3.9402c-0.18436 0.4926-0.53964 0.90254-1.001 1.155l-8.1479 4.459c-0.41817 0.22884-0.44672 0.81879-0.0526 1.0869l5.4751 3.7252c0.40291 0.27414 0.58616 0.77467 0.45549 1.2442l-0.84196 3.0251c-0.10758 0.38652-0.56213 0.55415-0.89491 0.33004zm25.654-30.594c-3.4629 0-10.138 2.0227-15.593 24.68-4.1 17.03-7.8557 18.965-9.919 19.007-1.1051 0.0226-1.7076-1.5696-1.1711-1.9798 0.37253-0.22641 1.1535-0.80303 1.1535-1.5516 0-0.85436-0.66165-1.3217-1.521-1.3017-0.88964 0.02072-1.7065 0.98255-1.7505 2.3158 0 1.7735 1.2416 3.7938 3.7009 3.7938 4.335 0 11.759-5.0498 15.399-20.158 2.0661-8.5762 5.2058-23.614 10.028-23.614 1.5974 0 1.5175 1.4328 1.0664 1.8125-0.45106 0.37973-0.95632 0.78658-0.99971 1.5338-0.04845 0.83454 0.55753 1.8182 1.4467 1.7975 1.2133-0.02825 2.1069-0.91548 2.1069-2.3008 0-2.2179-1.6252-4.034-3.9476-4.034z"/>
                        </svg>
                        <span>Faircamp {VERSION_ADAPTIVE_PATCH} Docs</span>
                    </a>
                    <div class="buttons">
                        <a class="open_page_nav" href="#page_nav">On this page</a>
                        <button class="open_search">
                            <span>Search</span>
                            <span>S</span>
                        </button>
                        <a class="open_section_nav" href="#section_nav">☰</a>
                    </div>
                </header>
                <dialog class="search" data-root-prefix="{root_prefix}">
                    <div class="inner">
                        <input autocomplete="off" placeholder="Search documentation" type="search">
                        <div class="results"></div>
                    </div>
                </dialog>
                <div class="split">
                    <nav class="section_nav" id="section_nav">
                        <div class="nav_inner">
                            <a class="close_section_nav" href="#">✕</a>
                            <div class="sections">
                                {sections}
                            </div>
                            <hr>
                            {pages}
                        </div>
                    </nav>
                    <main>
                        <div>
                            {body}
                        </div>
                    </main>
                    {page_nav}
                </div>
                <template id="copy_icon">
                    {copy_icon}
                </template>
                <template id="failed_icon">
                    {failed_icon}
                </template>
                <template id="success_icon">
                    {success_icon}
                </template>
            </body>
        </html>
    "##)
}
