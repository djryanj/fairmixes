// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use anstream::println;
use chrono::{Local};

use faircamp_core::{
    ProcessingMessageCategory,
    Reporter
};

use crate::style::{
    BLUE,
    BRIGHT_BLACK,
    DIMMED,
    MAGENTA,
    YELLOW
};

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
                println!("{BRIGHT_BLACK}{timestamp}{BRIGHT_BLACK:#} {BLUE}[ARCHIVE PROCESSING]{BLUE:#} {message}");
            }
            ProcessingMessageCategory::AudioAnalysis => {
                println!("{BRIGHT_BLACK}{timestamp}{BRIGHT_BLACK:#} {MAGENTA}[AUDIO ANALYSIS]{MAGENTA:#} {message}");
            }
            ProcessingMessageCategory::AudioProcessing => {
                println!("{BRIGHT_BLACK}{timestamp}{BRIGHT_BLACK:#} {BLUE}[AUDIO PROCESSING]{BLUE:#} {message}");
            }
            ProcessingMessageCategory::Cache => {
                println!("{BRIGHT_BLACK}{timestamp}{BRIGHT_BLACK:#} {MAGENTA}[CACHE]{MAGENTA:#} {message}");
            }
            ProcessingMessageCategory::ImageGeneration => {
                println!("{BRIGHT_BLACK}{timestamp}{BRIGHT_BLACK:#} {BLUE}[IMAGE GENERATION]{BLUE:#} {message}");
            }
            ProcessingMessageCategory::ImageProcessing => {
                println!("{BRIGHT_BLACK}{timestamp}{BRIGHT_BLACK:#} {BLUE}[IMAGE PROCESSING]{BLUE:#} {message}");
            }
            ProcessingMessageCategory::Warning => {
                println!("{BRIGHT_BLACK}{timestamp}{BRIGHT_BLACK:#} {YELLOW}[WARNING]{YELLOW:#} {message}");
            }
        }
    }
}
