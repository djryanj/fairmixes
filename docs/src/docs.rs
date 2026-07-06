// SPDX-FileCopyrightText: 2023-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::Path;

use crate::TransformedMarkdown;
use crate::transform_markdown;

use faircamp_version::VERSION_ADAPTIVE_PATCH;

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

    pub fn read(
        clean_urls: bool,
        latest: bool
    ) -> Docs {
        let var_latest = if latest {
            include_str!("../latest.md").replace("[var:version]", VERSION_ADAPTIVE_PATCH)
        } else {
            String::new()
        };

        let index_markdown = include_str!("../index.md").replace("[var:latest]", &var_latest);

        let index_content = match transform_markdown(&index_markdown) {
            Ok(transformed_markdown) => transformed_markdown,
            Err(err) => {
                panic!("Error in index.md ({err})");
            }
        };

        let index = Page {
            content: index_content,
            slug: String::from("index")
        };

        let index_suffix = if clean_urls {
            ""
        } else {
            "index.html"
        };

        let mut sections = Vec::new();

        let guide = Section {
            pages: read_pages(Path::new("docs/topics"), index_suffix),
            slug: String::from("guide"),
            title: String::from("Guide")
        };

        sections.push(guide);

        let reference = Section {
            pages: read_pages(Path::new("docs/reference"), index_suffix),
            slug: String::from("reference"),
            title: String::from("Reference")
        };

        sections.push(reference);

        let examples = Section {
            pages: read_pages(Path::new("docs/examples"), index_suffix),
            slug: String::from("examples"),
            title: String::from("Examples")
        };

        sections.push(examples);

        Docs {
            clean_urls,
            index,
            sections
        }
    }
}

fn read_pages(
    dir: &Path,
    index_suffix: &str
) -> Vec<Page> {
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

            let dir_name = dir
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string();

            let directives_replaced = replace_ref_directives(
                &dir_name,
                index_suffix,
                &slug,
                &content_markdown
            );

            let content = match transform_markdown(&directives_replaced) {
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

fn replace_ref_directives(
    dir_name: &str,
    index_suffix: &str,
    local_scope: &str,
    string: &str
) -> String {
    let mut split_on_ref = string.split("[ref:");

    // Entire text or text leading up to first "[ref:"
    let mut output = split_on_ref.next().unwrap().to_string();

    while let Some(token) = split_on_ref.next() {
        let (scoped_key, remainder) = token.split_once(']').unwrap();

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
        } else if let Some(key) = scoped_key.strip_prefix("universal.") {
            (key, "universal")
        } else {
            (scoped_key, local_scope)
        };

        let url = if dir_name == "reference" {
            if scope == local_scope {
                format!("#{scope}.{key}")
            } else {
                format!("../{scope}/{index_suffix}#{scope}.{key}")
            }
        } else {
            format!("../../reference/{scope}/{index_suffix}#{scope}.{key}")
        };

        let link = format!("[`{scoped_key}`]({url})");

        output.push_str(&link);
        output.push_str(remainder);
    }

    output
}
