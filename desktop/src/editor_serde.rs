// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::{ComponentHandle, SharedString};

use crate::{
    EditorSerde,
    EditorThemePaint,
    EditorWindow
};

impl EditorThemePaint {
    pub fn empty() -> EditorThemePaint {
        EditorThemePaint {
            accent_brightening: -1,
            accent_chroma: -1,
            accent_hue: -1,
            background_alpha: -1,
            background_image: SharedString::new(),
            base_chroma: -1,
            base_hue: -1,
            dynamic_range: -1
        }
    }

    pub fn is_empty(&self) -> bool {
        self.accent_brightening < 0 &&
        self.accent_chroma < 0 &&
        self.accent_hue < 0 &&
        self.background_alpha < 0 &&
        self.background_image == "" &&
        self.base_chroma < 0 &&
        self.base_hue < 0 &&
        self.dynamic_range < 0
    }
}

pub fn bind(editor_window: &EditorWindow) {
    let editor_serde = editor_window.global::<EditorSerde>();

    editor_serde.on_deserialize_theme_paint(move |string| {
        if string.is_empty() {
            EditorThemePaint::empty()
        } else {
            let mut split_iter = string.split('\n');

            let mut pop = || {
                let line = split_iter.next().unwrap();

                if line.is_empty() {
                    None
                } else {
                    Some(line)
                }
            };

            // IMPORTANT: The order must be kept in sync with the corresponding
            // FromEditorExtended/ToEditor trait implementations

            let accent_brightening = pop().map(|line| line.parse().unwrap()).unwrap_or(-1);
            let accent_chroma = pop().map(|line| line.parse().unwrap()).unwrap_or(-1);
            let accent_hue = pop().map(|line| line.parse().unwrap()).unwrap_or(-1);
            let background_alpha = pop().map(|line| line.parse().unwrap()).unwrap_or(-1);
            let background_image = pop().map(|line| line.into()).unwrap_or(SharedString::new());
            let base_chroma = pop().map(|line| line.parse().unwrap()).unwrap_or(-1);
            let base_hue = pop().map(|line| line.parse().unwrap()).unwrap_or(-1);
            let dynamic_range = pop().map(|line| line.parse().unwrap()).unwrap_or(-1);

            EditorThemePaint {
                accent_brightening,
                accent_chroma,
                accent_hue,
                background_alpha,
                background_image,
                base_chroma,
                base_hue,
                dynamic_range
            }
        }

    });

    editor_serde.on_serialize_theme_paint(move |theme_paint| {
        if theme_paint.is_empty() {
            SharedString::new()
        } else {
            let mut encoded = Vec::new();

            fn push_number(encoded: &mut Vec<String>, value: i32) {
                if value >= 0 {
                    encoded.push(value.to_string())
                } else {
                    encoded.push(String::new())
                }
            }

            // IMPORTANT: The order must be kept in sync with the corresponding
            // FromEditorExtended/ToEditor trait implementations

            push_number(&mut encoded, theme_paint.accent_brightening);
            push_number(&mut encoded, theme_paint.accent_chroma);
            push_number(&mut encoded, theme_paint.accent_hue);
            push_number(&mut encoded, theme_paint.background_alpha);

            encoded.push(theme_paint.background_image.to_string());

            push_number(&mut encoded, theme_paint.base_chroma);
            push_number(&mut encoded, theme_paint.base_hue);
            push_number(&mut encoded, theme_paint.dynamic_range);

            SharedString::from(&encoded.join("\n"))
        }
    });
}
