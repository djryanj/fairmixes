// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::Error;

use crate::ErrorData;

impl From<&Error> for ErrorData {
     fn from(error: &Error) -> ErrorData {
        let location = error
            .location()
            .unwrap_or_else(|| String::new())
            .into();

        let text = error.text().into();

        ErrorData {
            location,
            text
        }
    }
}
