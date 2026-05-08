// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::Path;

use indoc::formatdoc;

use crate::{
    Docs,
    Page,
    Section
};
use crate::layout;

pub fn render_page(
    docs: &Docs,
    docs_out_dir: &Path,
    next_page: Option<&Page>,
    page: &Page,
    previous_page: Option<&Page>,
    root_prefix: &str,
    search_js_hash: &str,
    section: Option<&Section>
) {
    let content = &page.content.html;
    let index_suffix = docs.index_suffix();

    let page_turner = if previous_page.is_some() || next_page.is_some() {
        let previous_page = previous_page
            .map(|page| {
                let slug = &page.slug;
                let title = &page.content.title;

                formatdoc!(r#"
                    <a href="../{slug}/{index_suffix}">
                        <span>Previous</span>
                        <span>{title}</span>
                    </a>
                "#)
            })
            .unwrap_or(String::new());

        let next_page = next_page
            .map(|page| {
                let slug = &page.slug;
                let title = &page.content.title;

                formatdoc!(r#"
                    <a class="next" href="../{slug}/{index_suffix}">
                        <span>Next</span>
                        <span>{title}</span>
                    </a>
                "#)
            })
            .unwrap_or(String::new());

        formatdoc!(r#"
            <div class="page_turner">
                {previous_page}
                {next_page}
            </div>
        "#)
    } else {
        String::new()
    };

    let body = formatdoc!(r#"
        {content}
        {page_turner}
    "#);

    let html = layout(
        &body,
        docs,
        page,
        root_prefix,
        search_js_hash,
        section
    );

    let page_path = match &section {
        Some(section) => {
            let page_dir = docs_out_dir
                    .join(&section.slug)
                    .join(&page.slug);

            fs::create_dir(&page_dir).unwrap();

            page_dir.join("index.html")
        }
        None => {
            docs_out_dir.join("index.html")
        }
    };

    fs::write(page_path, html).unwrap();
}
