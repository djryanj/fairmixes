// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

#[derive(Clone)]
pub struct Cancelled;

pub struct Processing<R: Reporter> {
    pub cancel_request: Mutex<Option<()>>,
    reporter: R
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
    pub fn cancel(&self) {
        *self.cancel_request.lock().unwrap() = Some(());
    }

    pub fn cancellation_checkpoint<E>(&self) -> Result<(), Cancelled> {
        if self.cancelled() {
            Err(Cancelled)
        } else {
            Ok(())
        }
    }

    pub fn cancelled(&self) -> bool {
        self.cancel_request.lock().unwrap().is_some()
    }

    pub fn new(reporter: R) -> Processing<R> {
        Processing {
            cancel_request: Mutex::new(None),
            reporter
        }
    }

    pub fn report(
        &self,
        category: ProcessingMessageCategory,
        message: impl Into<String>
    ) {
        self.reporter.report(category, message);
    }

    /// Clears the cancel request flag (for usage at the start of a build)
    pub fn reset(&self) {
        *self.cancel_request.lock().unwrap() = None;
    }
}
