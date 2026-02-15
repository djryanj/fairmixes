// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use faircamp_core::{
	ProcessingMessageCategory,
	Reporter
};

pub const BLUE: &str = "\x1b[34m";
pub const RESET: &str = "\x1b[0m";

pub struct CliReporter;

impl Reporter for CliReporter {
	fn report(
		&self,
		category: ProcessingMessageCategory,
		message: impl Into<String>
	) {
		let message = message.into();
		match category {
			ProcessingMessageCategory::AudioProcessing => {
				println!("{BLUE}[AUDIO PROCESSING] {message} {RESET}");
			}
		}
	}
}
