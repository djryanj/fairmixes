// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::UnrecognizedSetting;

use crate::UnrecognizedSettingData;

impl UnrecognizedSettingData {
    pub fn new(
        index: usize,
        unrecognized_setting: &UnrecognizedSetting
    ) -> UnrecognizedSettingData {
        let content = (&unrecognized_setting.content).into();

        let error = unrecognized_setting.render_error().into();

        UnrecognizedSettingData {
            content,
            error,
            index: index as i32
        }
    }
}
