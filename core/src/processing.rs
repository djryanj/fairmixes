// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

pub struct Processing<R: Reporter> {
    pub reporter: R
}

pub struct ProcessingMessage {
    pub category: ProcessingMessageCategory,
    pub text: String
}

pub enum ProcessingMessageCategory {
    AudioProcessing
}

pub trait Reporter {
    fn report(
        &self,
        category: ProcessingMessageCategory,
        message: impl Into<String>
    );
}

impl<R: Reporter> Processing<R> {
    pub fn new(reporter: R) -> Processing<R> {
        Processing {
            reporter
        }
    }
}
