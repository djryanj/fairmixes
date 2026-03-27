// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::UnrecognizedOption;

use crate::{
    UnrecognizedOptionData
};

impl From<&UnrecognizedOption> for UnrecognizedOptionData {
    fn from(unrecognized_option: &UnrecognizedOption) -> UnrecognizedOptionData {
        let content = (&unrecognized_option.content).into();

        let error = unrecognized_option.render_error().into();

        UnrecognizedOptionData {
            content,
            error
        }
    }
}
