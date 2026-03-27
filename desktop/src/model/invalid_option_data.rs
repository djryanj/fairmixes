// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use slint::SharedString;

use faircamp_core::{
    DerivedScope,
    InvalidTypeTrait,
    Scoping,
    Setting
};

use crate::{
    InvalidOptionData
};

impl InvalidOptionData {
    pub fn from_invalid<S: Scoping, T>(
        invalid: &impl InvalidTypeTrait,
        setting: &Setting<S, T>
    ) -> InvalidOptionData {
        let key = &setting.key;
        let scope = DerivedScope::new(
            invalid.explicit_scope(),
            setting.scope
        );

        let content = SharedString::from(invalid.content());
        let error = SharedString::from(invalid.error().render(key, &scope));

        InvalidOptionData {
            content,
            error
        }
    }
}
