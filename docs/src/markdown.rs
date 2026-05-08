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
        default: bool,
        heading_level: u8,
        id: String,
        key: String,
        scope: String
    }
}

#[derive(Debug, PartialEq)]
pub struct TransformedMarkdown {
    pub html: String,
    pub outline: Vec<OutlineItem>,
    pub title: String
}

pub fn transform_markdown(
    local_scope: &str,
    markdown: &str
) -> Result<TransformedMarkdown, String> {
    let mut html = String::new();
    let parser = Parser::new(markdown);

    let mut inside_eno_codeblock = false;
    let mut inside_folder_example_codeblock = false;
    let mut inside_heading = None;
    let mut outline = Vec::new();

    let mut used_ids = HashSet::new();
    let mut title = None;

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
                    let (
                        default,
                        setting,
                        text
                    ) = if let Some(key) = text.strip_prefix("default+setting:") {
                        (true, true, key.to_string())
                    } else if let Some(key) = text.strip_prefix("setting:") {
                        (false, true, key.to_string())
                    } else {
                        (false, false, text.to_string())
                    };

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

                    used_ids.insert(id.clone());

                    let anchor = format!(r#"<a id="{id}"></a>"#);
                    let anchor_event = Event::Html(anchor.into());

                    transformed_events.push(anchor_event);

                    if setting {
                        let key = text.to_string();
                        let scope = local_scope.to_string();

                        let default_badge = if default {
                            format!(r#"<span class="badge default">Default-able</span>"#)
                        } else {
                            format!(r#"<span class="badge local">Local-only</span>"#)
                        };

                        let hint_badge = if default {
                            format!(r#"<span class="">Use the prefixed form <code>{scope}.{key}</code> outside of {scope} manifests</span>"#)
                        } else {
                            format!(r#"<span class="">Use within {scope} manifests only (prefixing is optional)</span>"#)
                        };

                        let html = formatdoc!(r#"
                            <div>{key}</div>
                            <div class="ref">
                                {default_badge}
                                {hint_badge}
                            </div>
                        "#);

                        let outline_item = OutlineItem::Setting {
                            default,
                            heading_level: level,
                            id,
                            key,
                            scope
                        };

                        outline.push(outline_item);

                        let html_event = Event::Html(html.into());

                        transformed_events.push(html_event);

                        continue;
                    } else if level == 1 && title.is_none() {
                        title = Some(text.to_string());

                        let outline_item = OutlineItem::PageTitle {
                            id,
                            title: text.to_string()
                        };

                        outline.push(outline_item);
                    } else {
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

    let title = match title {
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
