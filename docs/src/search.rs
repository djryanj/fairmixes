// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_util::js_escape_inside_single_quoted_string;

use crate::{
    Docs,
    OutlineItem,
    Page,
    Section,
    SettingType
};

const SEARCH_JS: &str = include_str!("../assets/search.js");

pub fn item_js(
    index_suffix: &str,
    outline_item: &OutlineItem,
    page: &Page,
    section: &Section
) -> String {
    let mut item_props = Vec::new();

    let item_id;
    let item_title;

    match &outline_item {
        OutlineItem::Heading { id, title, .. } => {
            item_id = id;
            item_title = title.to_string();
        }
        OutlineItem::PageTitle { id, title, .. } => {
            item_id = id;
            item_title = title.to_string();
        }
        OutlineItem::Setting { id, key, scope, .. } => {
            item_id = id;
            item_title = format!("{scope}.{key}");
        }
    }

    let section_title = &section.title;
    item_props.push(format!("section:'{section_title}'"));

    if let OutlineItem::Setting { setting_type, .. } = outline_item {
        let setting = match setting_type {
            SettingType::Defaultable => "defaultable",
            SettingType::Local => "local",
            SettingType::Universal => "universal"
        };

        item_props.push(format!("setting:'{setting}'"));
    }

    let title_escaped = js_escape_inside_single_quoted_string(&item_title);
    item_props.push(format!("title:'{title_escaped}'"));

    let page_slug = &page.slug;
    let section_slug = &section.slug;
    let url = format!("{section_slug}/{page_slug}/{index_suffix}#{item_id}");
    item_props.push(format!("url:'{url}'"));

    let item_props_joined = item_props.join(",");

    format!("{{{item_props_joined}}}")
}

pub fn render_js(docs: &Docs) -> String {
    let index_suffix = docs.index_suffix();

    let mut search_items = Vec::new();

    for section in &docs.sections {
        for page in &section.pages {
            for outline_item in &page.content.outline {
                let item = item_js(
                    index_suffix,
                    outline_item,
                    page,
                    section
                );

                search_items.push(item);
            }
        }
    }

    let search_items = search_items.join(",");

    let mut js = formatdoc!(r#"
        const searchItems = [{search_items}];
    "#);

    js.push_str(SEARCH_JS);

    js
}
