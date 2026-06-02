// SPDX-FileCopyrightText: 2023-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;

use enolib::HtmlPrinter;
use indoc::formatdoc;
use pulldown_cmark::{
    CodeBlockKind,
    Event,
    HeadingLevel,
    Parser,
    Tag,
    TagEnd
};
use pulldown_cmark::html::push_html;
use slug::slugify;

use crate::transform_folder_example;

#[derive(Debug, PartialEq)]
pub enum OutlineItem {
    Heading {
        level: u8,
        id: String,
        title: String
    },
    PageTitle {
        id: String,
        title: String
    },
    Setting {
        heading_level: u8,
        id: String,
        key: String,
        scope: String,
        setting_type: SettingType,
    }
}

#[derive(Debug, PartialEq)]
pub enum SettingType {
    Defaultable,
    Local,
    Universal
}

#[derive(Debug, PartialEq)]
pub struct TransformedMarkdown {
    pub html: String,
    pub outline: Vec<OutlineItem>,
    pub title: String
}

pub fn transform_markdown(markdown: &str) -> Result<TransformedMarkdown, String> {
    let mut html = String::new();
    let parser = Parser::new(markdown);

    let mut inside_eno_codeblock = false;
    let mut inside_folder_example_codeblock = false;
    let mut inside_heading = None;
    let mut outline = Vec::new();

    let mut page_title = None;
    let mut used_ids = HashSet::new();

    let mut transformed_events = Vec::new();

    for event in parser {
        match &event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(language))) => {
                if &**language == "eno" {
                    inside_eno_codeblock = true;
                } else if &**language == "folder_example" {
                    inside_folder_example_codeblock = true;
                    continue;
                }
            }
            Event::Start(Tag::Heading { level, .. }) => {
                let level = match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6
                };

                inside_heading = Some(level);
            }
            Event::End(TagEnd::CodeBlock) => {
                inside_eno_codeblock = false;

                if inside_folder_example_codeblock {
                    inside_folder_example_codeblock = false;
                    continue;
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                inside_heading = None;
            }
            Event::Text(text) => {
                if inside_eno_codeblock {
                    // Fenced code comes with a trailing line break here, we trim it away
                    let eno_source = text.trim_end();
                    let document = match enolib::parse(eno_source) {
                        Ok(document) => document,
                        Err(err) => panic!("Syntax error in {} ({})", text, err)
                    };
                    let syntax_highlighted = document.snippet_with_options(&HtmlPrinter, false);

                    let html_event = Event::Html(syntax_highlighted.into());

                    transformed_events.push(html_event);

                    continue;
                } else if inside_folder_example_codeblock {
                    // Fenced code comes with a trailing line break here, we trim it away
                    let source = text.trim_end();
                    let text = transform_folder_example(source)?;

                    let html_event = Event::Html(text.into());

                    transformed_events.push(html_event);

                    continue;
                } else if let Some(level) = inside_heading {
                    let mut anchor_processing = |text: &str, unmodified_use: bool| {
                        let id = if unmodified_use {
                            if used_ids.contains(text) {
                                let message = format!("Anchor id '{text}' for setting collides with another, but may not be deduplicated");
                                return Err(message);
                            }

                            text.to_string()
                        } else {
                            let mut id = slugify(&text);

                            if used_ids.contains(&id) {
                                let mut duplicate_index = 2;

                                loop {
                                    let deduplicated_id = format!("{id}-{duplicate_index}");

                                    if !used_ids.contains(&deduplicated_id) {
                                        id = deduplicated_id;
                                        break;
                                    }

                                    duplicate_index += 1;
                                }
                            }

                            id
                        };

                        used_ids.insert(id.clone());

                        let anchor = format!(r#"<a id="{id}"></a>"#);
                        let anchor_event = Event::Html(anchor.into());

                        transformed_events.push(anchor_event);

                        Ok(id)
                    };

                    if text.contains("@setting") {
                        let (key, scope, token) = text
                            .split_whitespace()
                            .find_map(|token| {
                                if token.starts_with('@') {
                                    None
                                } else {
                                    let (scope, key) = token
                                        .split_once('.')
                                        .expect("@setting directive without scope");

                                    let key = key.to_string();

                                    let scope = if scope == "universal" {
                                        String::from("*")
                                    } else {
                                        scope.to_string()
                                    };

                                    Some((key, scope, token))
                                }
                            })
                            .expect("@setting directive without setting key");

                        let id = anchor_processing(token, true)?;

                        let type_badge;
                        let hint_badge;
                        let setting_type;

                        if text.contains("@defaultable") {
                            setting_type = SettingType::Defaultable;
                            type_badge = format!(r#"<span class="badge defaultable">Default-able</span>"#);
                            hint_badge = format!(r#"<span>Use the prefixed form <code>{scope}.{key}</code> outside of {scope} manifests</span>"#);
                        } else if text.contains("@universal") {
                            setting_type = SettingType::Universal;
                            type_badge = format!(r#"<span class="badge universal">Universal</span>"#);
                            hint_badge = format!(r#"<span>Use the prefixed form <code>{scope}.{key}</code> for universal declarations</span>"#);
                        } else {
                            setting_type = SettingType::Local;
                            type_badge = format!(r#"<span class="badge local">Local-only</span>"#);
                            hint_badge = format!(r#"<span>This {scope} setting can not inherit default values from other manifests</span>"#);
                        }

                        let html = formatdoc!(r#"
                            <div>{key}</div>
                            <div class="ref">
                                {type_badge}
                                {hint_badge}
                            </div>
                        "#);

                        let outline_item = OutlineItem::Setting {
                            heading_level: level,
                            id,
                            key,
                            scope,
                            setting_type
                        };

                        outline.push(outline_item);

                        let html_event = Event::Html(html.into());

                        transformed_events.push(html_event);

                        continue;
                    } else if level == 1 && page_title.is_none() {
                        let id = anchor_processing(text, false)?;

                        let outline_item = OutlineItem::PageTitle {
                            id,
                            title: text.to_string()
                        };

                        outline.push(outline_item);

                        page_title = Some(text.to_string());
                    } else {
                        let id = anchor_processing(text, false)?;

                        let outline_item = OutlineItem::Heading {
                            id,
                            level,
                            title: text.to_string()
                        };

                        outline.push(outline_item);
                    }
                }
            }
            _ => ()
        }

        transformed_events.push(event);
    }

    push_html(&mut html, transformed_events.into_iter());

    let title = match page_title {
        Some(title) => title,
        None => {
            let message = String::from("Page does not have a top level heading (e.g. '# Example heading'), but this is mandatory for deriving the page title.");

            return Err(message);
        }
    };

    let transformed_markdown = TransformedMarkdown {
        html,
        outline,
        title
    };

    Ok(transformed_markdown)
}
