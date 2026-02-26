// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{Local};

use faircamp_core::{
    ProcessingMessageCategory,
    Reporter
};

#[cfg(not(target_os = "windows"))]
macro_rules! color {
    (blue) => ("\x1b[34m");
    (cyan) => ("\x1b[36m"); // previously used for stats
    (magenta) => ("\x1b[35m");
    (red) => ("\x1b[31m");
    (reset) => ("\x1b[0m");
    (yellow) => ("\x1b[33m"); // previously used for warn_discouraged
}

// TODO: Replace with terminal capability based approach, this is
//       just to temporarily fix the situation in Windows command prompt.
#[cfg(target_os = "windows")]
macro_rules! color {
    (blue) => ("");
    (cyan) => ("");
    (magenta) => ("");
    (red) => ("");
    (reset) => ("");
    (yellow) => ("");
}

pub struct CliReporter;

impl Reporter for CliReporter {
    fn report(
        &self,
        category: ProcessingMessageCategory,
        message: impl Into<String>
    ) {
        let date_time = Local::now();
        let timestamp = date_time.format("%H:%M");

        let message = message.into();
        match category {
            ProcessingMessageCategory::ArchiveProcessing => {
                println!("{timestamp} {}[ARCHIVE PROCESSING] {message} {}", color!(blue), color!(reset));
            }
            ProcessingMessageCategory::AudioAnalysis => {
                println!("{timestamp} {}[AUDIO ANALYSIS] {message} {}", color!(magenta), color!(reset));
            }
            ProcessingMessageCategory::AudioProcessing => {
                println!("{timestamp} {}[AUDIO PROCESSING] {message} {}", color!(blue), color!(reset));
            }
            ProcessingMessageCategory::Cache => {
                println!("{timestamp} {}[CACHE] {message} {}", color!(magenta), color!(reset));
            }
            ProcessingMessageCategory::ImageGeneration => {
                println!("{timestamp} {}[IMAGE GENERATION] {message} {}", color!(blue), color!(reset));
            }
            ProcessingMessageCategory::ImageProcessing => {
                println!("{timestamp} {}[IMAGE PROCESSING] {message} {}", color!(blue), color!(reset));
            }
            ProcessingMessageCategory::Warning => {
                println!("{timestamp} {}[WARNING] {message} {}", color!(yellow), color!(reset));
            }
        }
    }
}
