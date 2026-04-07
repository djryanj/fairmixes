// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::SourcePath;

pub enum Error {
    Text(String),
    WithColumn {
        column: u32,
        line_number: u32,
        source_path: SourcePath,
        text: String
    },
    WithLineNumber {
        line_number: u32,
        source_path: SourcePath,
        text: String
    },
    WithSourcePath {
        source_path: SourcePath,
        text: String
    }
}

impl Error {
    pub fn location(&self) -> Option<String> {
        match self {
            Error::Text(_) => None,
            Error::WithColumn { column, line_number, source_path, .. } => {
                let source_path = source_path.filesystem_relative();
                let location = format!("{source_path}:{line_number}:{column}");

                Some(location)
            }
            Error::WithLineNumber { line_number, source_path, .. } => {
                let source_path = source_path.filesystem_relative();
                let location = format!("{source_path}:{line_number}");

                Some(location)
            }
            Error::WithSourcePath { source_path, .. } => {
                let location = source_path.filesystem_relative();

                Some(location)
            }
        }
    }

    pub fn text(&self) -> &str {
        match self {
            Error::Text(text) => text,
            Error::WithColumn { text, .. } => text,
            Error::WithLineNumber { text, .. } => text,
            Error::WithSourcePath { text, .. } => text
        }
    }

    pub fn with_column(
        column: u32,
        line_number: u32,
        source_path: SourcePath,
        text: impl Into<String>
    ) -> Error {
        Error::WithColumn {
            column,
            line_number,
            source_path,
            text: text.into()
        }
    }

    pub fn with_line_number(
        line_number: u32,
        source_path: SourcePath,
        text: impl Into<String>
    ) -> Error {
        Error::WithLineNumber {
            line_number,
            source_path,
            text: text.into()
        }
    }

    pub fn with_source_path(
        source_path: SourcePath,
        text: impl Into<String>
    ) -> Error {
        Error::WithSourcePath {
            source_path,
            text: text.into()
        }
    }

    pub fn with_text(text: impl Into<String>) -> Error {
        Error::Text(text.into())
    }
}
