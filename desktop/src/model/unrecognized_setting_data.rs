// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::SharedString;

use faircamp_core::UnrecognizedSetting;

use crate::UnrecognizedSettingData;

impl UnrecognizedSettingData {
    pub fn new(
        index: usize,
        unrecognized_setting: &UnrecognizedSetting
    ) -> UnrecognizedSettingData {
        let content = (&unrecognized_setting.content).into();

        let error = unrecognized_setting.render_error().into();
        let key = SharedString::from(&unrecognized_setting.key);
        let line_begin = *unrecognized_setting.line_range.start() as i32;
        let line_end = *unrecognized_setting.line_range.end() as i32;

        UnrecognizedSettingData {
            content,
            error,
            index: index as i32,
            key,
            line_begin,
            line_end
        }
    }
}
