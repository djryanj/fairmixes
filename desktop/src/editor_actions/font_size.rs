// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use slint::ComponentHandle;

use crate::{
    EditorActions,
    EditorState,
    EditorWindow,
    GuiContext
};

/// The slint window default-font-size is 0, which translates to whichever is
/// the font size used by the user's system. When the user first increases or
/// decreases the font size we don't actually know the absolute value from
/// which we depart, so we're assuming it is what we experimentally
/// discovered to be correct at least on some systems (represented by this
/// variable).
/// (https://docs.slint.dev/latest/docs/slint/reference/window/window/#default-font-size)
const SPECULATIVE_DEFAULT_FONT_SIZE: f32 = 13.5;

const MAX_FONT_SIZE: f32 = 32.0;
const MIN_FONT_SIZE: f32 = 10.0;

pub fn bind_font_size_callbacks(
    editor_window: &EditorWindow,
    gui_context: &Arc<GuiContext>
) {
    let editor_actions = editor_window.global::<EditorActions>();

    let editor_config = gui_context.editor_config.clone();
    let editor_window_weak = editor_window.as_weak();
    editor_actions.on_decrease_font_size(move || {
        let decreased_font_size = {
            let mut editor_config = editor_config.lock().unwrap();

            let mut decreased_font_size = if let Some(font_size) = editor_config.font_size() {
                font_size - 1.0
            } else {
                SPECULATIVE_DEFAULT_FONT_SIZE - 1.0
            };

            if decreased_font_size < MIN_FONT_SIZE {
                decreased_font_size = MIN_FONT_SIZE;
            }

            editor_config.set_font_size(Some(decreased_font_size));

            decreased_font_size
        };

        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        editor_state.set_font_size(decreased_font_size);
    });

    let editor_config = gui_context.editor_config.clone();
    let editor_window_weak = editor_window.as_weak();
    editor_actions.on_increase_font_size(move || {
        let increased_font_size = {
            let mut editor_config = editor_config.lock().unwrap();

            let mut increased_font_size = if let Some(font_size) = editor_config.font_size() {
                font_size + 1.0
            } else {
                SPECULATIVE_DEFAULT_FONT_SIZE + 1.0
            };

            if increased_font_size > MAX_FONT_SIZE {
                increased_font_size = MAX_FONT_SIZE;
            }

            editor_config.set_font_size(Some(increased_font_size));

            increased_font_size
        };

        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        editor_state.set_font_size(increased_font_size);
    });

    let editor_config = gui_context.editor_config.clone();
    let editor_window_weak = editor_window.as_weak();
    editor_actions.on_reset_font_size(move || {
        let editor_window = editor_window_weak.unwrap();
        let editor_state = editor_window.global::<EditorState>();

        editor_config.lock().unwrap().set_font_size(None);
        editor_state.set_font_size(0.0);
    });
}
