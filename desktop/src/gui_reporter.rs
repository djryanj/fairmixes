// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use chrono::{DateTime, Local};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::mpsc::channel;

use faircamp_core::{
	ProcessingMessageCategory,
	Reporter
};

pub struct GuiReporterReceiver {
    pub messages: Vec<ProcessingMessage>,
    receiver: Receiver<ProcessingMessage>
}

pub struct GuiReporterSender {
    pub sender: Sender<ProcessingMessage>
}

#[derive(Clone)]
pub struct ProcessingMessage {
    pub category: ProcessingMessageCategory,
    pub text: String,
    pub timestamp: DateTime<Local>
}

pub fn gui_reporter() -> (GuiReporterReceiver, GuiReporterSender) {
    let (sender, receiver) = channel();

    let receiver = GuiReporterReceiver::new(receiver);
    let sender = GuiReporterSender::new(sender);

    (receiver, sender)
}

impl GuiReporterReceiver {
    pub fn new(receiver: Receiver<ProcessingMessage>) -> GuiReporterReceiver {
        GuiReporterReceiver {
            messages: Vec::new(),
            receiver
        }
    }

    pub fn receive(&mut self) -> Option<&[ProcessingMessage]> {
        let mut previous_len = self.messages.len();

        while let Ok(message) = self.receiver.try_recv() {
            self.messages.push(message);
        }

        if self.messages.len() > previous_len {
            let new_messages = &self.messages[previous_len..];
            Some(new_messages)
        } else {
            None
        }
    }
}

impl GuiReporterSender {
    pub fn new(sender: Sender<ProcessingMessage>) -> GuiReporterSender {
        GuiReporterSender {
            sender
        }
    }
}

impl Reporter for GuiReporterSender {
	fn report(
		&self,
		category: ProcessingMessageCategory,
		message: impl Into<String>
	) {
        let text = message.into();
        let timestamp = Local::now();

        let message = ProcessingMessage {
            category,
            text,
            timestamp
        };

        self.sender.send(message).unwrap();
    }
}
