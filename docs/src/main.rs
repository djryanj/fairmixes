// SPDX-FileCopyrightText: 2023-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::PathBuf;

use faircamp_util::url_safe_hash_base64;

mod args;
mod docs;
mod folder_example;
mod layout;
mod markdown;
mod page;
mod search;

use docs::{
    Docs,
    Page,
    Section
};
use folder_example::transform_folder_example;
use layout::layout;
use markdown::{OutlineItem, SettingType, TransformedMarkdown};
use markdown::transform_markdown;
use page::render_page;

pub fn main() {
    let args = args::parse();

    let clean_urls = args.get_flag("clean-urls");
    let docs_out_dir = args.get_one::<PathBuf>("docs-out-dir").unwrap();
    let latest = args.get_flag("latest");

    let docs = Docs::read(clean_urls, latest);

    if docs_out_dir.exists() {
        let _ = fs::remove_dir_all(&docs_out_dir);
    }

    fs::create_dir(&docs_out_dir).unwrap();

    let search_js = search::render_js(&docs);
    let search_js_hash = url_safe_hash_base64(&search_js);

    fs::write(
        docs_out_dir.join("search.js"),
        search_js
    ).unwrap();

    let index_root_prefix = "";

    render_page(
        &docs,
        &docs_out_dir,
        None,
        &docs.index,
        None,
        index_root_prefix,
        &search_js_hash,
        None
    );

    let page_root_prefix = "../../";

    for section in &docs.sections {
        let mut previous_page = None;
        let mut pages_iter = section.pages.iter().peekable();

        let section_dir = docs_out_dir
            .join(&section.slug);

        fs::create_dir(section_dir).unwrap();

        while let Some(page) = pages_iter.next() {
            let next_page = pages_iter.peek().map(|page| *page);

            render_page(
                &docs,
                &docs_out_dir,
                next_page,
                page,
                previous_page,
                page_root_prefix,
                &search_js_hash,
                Some(section)
            );

            previous_page = Some(page);
        }
    }

    fs::copy(
        "docs/assets/clipboard.js",
        docs_out_dir.join("clipboard.js")
    ).unwrap();

    fs::copy(
        "docs/assets/docs.css",
        docs_out_dir.join("docs.css")
    ).unwrap();

    fs::copy(
        "assets/favicon.svg",
        docs_out_dir.join("favicon.svg")
    ).unwrap();

    fs::copy(
        "assets/favicon_dark.png",
        docs_out_dir.join("favicon_dark.png")
    ).unwrap();

    fs::copy(
        "assets/favicon_light.png",
        docs_out_dir.join("favicon_light.png")
    ).unwrap();

    fs::copy(
        "docs/assets/fira-mono-v14-latin_latin-ext-regular.woff2",
        docs_out_dir.join("fira-mono-v14-latin_latin-ext-regular.woff2")
    ).unwrap();

    fs::copy(
        "docs/assets/stack-sans-headline-v1-latin-regular.woff2",
        docs_out_dir.join("stack-sans-headline-v1-latin-regular.woff2")
    ).unwrap();

    fs::copy(
        "docs/assets/titillium-web-v15-latin_latin-ext-regular.woff2",
        docs_out_dir.join("titillium-web-v15-latin_latin-ext-regular.woff2")
    ).unwrap();

    fs::copy(
        "docs/assets/titillium-web-v15-latin_latin-ext-italic.woff2",
        docs_out_dir.join("titillium-web-v15-latin_latin-ext-italic.woff2")
    ).unwrap();
}
