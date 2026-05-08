// SPDX-FileCopyrightText: 2023-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::Path;

use crate::TransformedMarkdown;
use crate::transform_markdown;

pub struct Docs {
    pub clean_urls: bool,
    pub index: Page,
    pub sections: Vec<Section>
}

#[derive(PartialEq)]
pub struct Page {
    pub content: TransformedMarkdown,
    pub slug: String
}

#[derive(PartialEq)]
pub struct Section {
    pub pages: Vec<Page>,
    pub slug: String,
    pub title: String
}

impl Docs {
    pub fn index_suffix(&self) -> &str {
        if self.clean_urls {
            ""
        } else {
            "index.html"
        }
    }

    pub fn read(clean_urls: bool) -> Docs {
        let index_content = match transform_markdown("", include_str!("../index.md")) {
            Ok(transformed_markdown) => transformed_markdown,
            Err(err) => {
                panic!("Error in index.md ({err})");
            }
        };

        let index = Page {
            content: index_content,
            slug: String::from("index")
        };

        let mut sections = Vec::new();

        {
            let guide = Section {
                pages: read_pages(Path::new("docs/topics")),
                slug: String::from("guide"),
                title: String::from("Guide")
            };

            sections.push(guide);

            let reference = Section {
                pages: read_pages(Path::new("docs/reference")),
                slug: String::from("reference"),
                title: String::from("Reference")
            };

            sections.push(reference);

            let examples = Section {
                pages: read_pages(Path::new("docs/examples")),
                slug: String::from("examples"),
                title: String::from("Examples")
            };

            sections.push(examples);
        }

        Docs {
            clean_urls,
            index,
            sections
        }
    }
}

fn read_pages(dir: &Path) -> Vec<Page> {
    let mut pages = fs::read_dir(dir)
        .unwrap()
        .flatten()
        .collect::<Vec<_>>();

    pages.sort_by_key(|dir_entry| dir_entry.file_name());

    pages
        .into_iter()
        .map(|dir_entry| {
            let path = dir_entry.path();
            let file_stem = path.file_stem().unwrap().to_string_lossy();

            let slug = match file_stem.split_once('-') {
                Some((first_token, remaining_tokens)) => {
                    match first_token.parse::<usize>() {
                        Ok(_) => remaining_tokens.to_string(),
                        Err(_) => file_stem.to_string()
                    }
                }
                None => file_stem.to_string()
            };

            let content_markdown = fs::read_to_string(&path).unwrap();

            let directives_replaced = replace_ref_directives(&slug, &content_markdown);

            let content = match transform_markdown(&slug, &directives_replaced) {
                Ok(transformed_markdown) => transformed_markdown,
                Err(err) => {
                    let path_display = path.display();
                    panic!("Error in {path_display} ({err})");
                }
            };

            Page {
                content,
                slug
            }
        })
        .collect()
}

fn replace_ref_directives(local_scope: &str, string: &str) -> String {
    let mut split_on_ref = string.split("[ref:");

    // Entire text or text leading up to first "[ref:"
    let mut output = split_on_ref.next().unwrap().to_string();

    while let Some(part) = split_on_ref.next() {
        let (scoped_key, remainder) = part.split_once(']').unwrap();

        let (key, scope) = if let Some(key) = scoped_key.strip_prefix("artist.") {
            (key, "artist")
        } else if let Some(key) = scoped_key.strip_prefix("catalog.") {
            (key, "catalog")
        } else if let Some(key) = scoped_key.strip_prefix("multitrack.") {
            (key, "multitrack")
        } else if let Some(key) = scoped_key.strip_prefix("site.") {
            (key, "site")
        } else if let Some(key) = scoped_key.strip_prefix("track.") {
            (key, "track")
        } else {
            (scoped_key, local_scope)
        };

        // TODO: Final layout (separate pages vs. anchors etc.)
        let url = if scope == local_scope {
            format!("../{key}.html")
        } else {
            format!("../../{scope}/{key}.html")
        };

        let link = format!("[{scoped_key}]({url})");

        output.push_str(&link);
        output.push_str(remainder);
    }

    output
}
