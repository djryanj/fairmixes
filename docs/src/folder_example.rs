// SPDX-FileCopyrightText: 2023-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

pub fn transform_folder_example(source: &str) -> Result<String, String> {
    struct Node {
        comment: Option<String>,
        level: u8,
        name: String
    }

    let mut used_indentation = None;

    let nodes: Vec<Node> = source
        .lines()
        .map(|line| {
            let mut indentation: u8 = 0;
            let mut remainder = line;

            while remainder.starts_with(' ') {
                indentation += 1;
                remainder = &remainder[1..];
            }

            let level = if indentation > 0 {
                if let Some(used_indentation) = used_indentation {
                    if indentation % used_indentation != 0 {
                        let message = format!("Inconsistent indentation in folder_example block: Used indentation is {used_indentation} spaces but {indentation} spaces encountered.");
                        return Err(message)
                    } else {
                        indentation / used_indentation
                    }
                } else {
                    used_indentation = Some(indentation);

                    1
                }
            } else {
                0
            };

            let (comment, name) = match remainder.split_once("--") {
                Some((left, right)) => {
                    let comment = right.trim().to_string();
                    let name = left.trim().to_string();

                    (Some(comment), name)
                }
                None => {
                    let name = remainder.trim().to_string();

                    (None, name)
                }
            };

            let node = Node {
                comment,
                name,
                level
            };

            Ok(node)
        })
        .collect::<Result<_, _>>()?;

    let nodes_html = nodes
        .iter()
        .map(|node| {
            let name = &node.name;

            let icon = if name.ends_with('/') {
                faircamp_icons::directory(Some("Directory"))
            } else if name.ends_with(".eno") {
                faircamp_icons::faircamp(Some("Manifest"))
            } else if
                // TODO: Generalize (possibly linking it to faircamp's core/supported formats)
                name.ends_with(".jpg") ||
                name.ends_with(".jpeg") ||
                name.ends_with(".png")
            {
                // TODO: Image file icon
                faircamp_icons::artist(Some("Image file"))
            } else if
                // TODO: Generalize (possibly linking it to faircamp's core/supported formats)
                name.ends_with(".aiff") ||
                name.ends_with(".flac") ||
                name.ends_with(".mp3") ||
                name.ends_with(".wav")
            {
                // TODO: Audio file icon
                faircamp_icons::track(Some("Audio file"))
            } else if name == "..." {
                String::from(r#"<span style="height: 1em; width: 1em;"></span>"#)
            } else {
                // TODO: File icon
                String::from(r#"<span style="height: 1em; width: 1em;"></span>"#)
            };

            let comment = node.comment
                .as_ref()
                .map(|comment| format!(r#"<span>{comment}</span>"#))
                .unwrap_or(String::new());

            let name = &name;

            let offset = 0.5 + node.level as f32;

            formatdoc!(r#"
                <div style="padding-left: {offset}rem;">
                    {icon}
                    <span>{name}</span>
                    {comment}
                </div>
            "#)
        })
        .collect::<Vec<_>>()
        .join("\n");

    let html = formatdoc!(r#"
        <div class="folder_example">
            {nodes_html}
        </div>
    "#);

    Ok(html)
}
