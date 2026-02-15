// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex};

use faircamp_core::{
	ProcessingMessage,
	ProcessingMessageCategory,
	Reporter
};

pub struct GuiReporter {
	pub messages: Arc<Mutex<Vec<ProcessingMessage>>>
}

impl GuiReporter {
    pub fn new() -> GuiReporter {
        GuiReporter  {
            messages: Arc::new(Mutex::new(Vec::new()))
        }
    }
}

impl Reporter for GuiReporter {
	fn report(
		&self,
		category: ProcessingMessageCategory,
		message: impl Into<String>
	) {
        let mut messages = self.messages.lock().unwrap();

        let text = message.into();

        let message = ProcessingMessage {
            category,
            text
        };

        messages.push(message);
    }
}

// TODO: Later use for async reporting
// use std::thread;
// use std::time::Duration;
// let messages = processing.messages.clone();

// // Something non-ideal about this approach (display messages through
// // repeated polling instead of through a direct handling closure that we
// // pass to Processing (which is type-wise complex, but should be
// // do-able?))
// thread::spawn(move || {
//     let mut seen_messages = 0;

//     loop {
//         thread::sleep(Duration::from_secs(1));

//         if let Ok(messages) = messages.lock() {
//             if seen_messages < messages.len() {
//                 for message in &messages[seen_messages..] {
//                     // TODO: Utilize categories (e.g. audio processing = blue + AUDIO PROCESSING)
//                     let text = &message.text;

//                     println!("{text}");
//                 }
//             }

//             seen_messages = messages.len();
//         }
//     }
// });
