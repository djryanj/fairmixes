// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

pub struct Processing<R: Reporter> {
    pub reporter: R
}

#[derive(Clone)]
pub enum ProcessingMessageCategory {
    ArchiveProcessing,
    AudioAnalysis,
    AudioProcessing,
    Cache,
    ImageGeneration,
    ImageProcessing,
    Warning
}

pub trait Reporter: Send + Sync {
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
