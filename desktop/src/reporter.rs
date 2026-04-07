// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::rc::Rc;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Local};
use slint::{
    SharedString,
    VecModel,
    Weak
};

use faircamp_core::{
	ProcessingMessageCategory,
	Reporter
};

use crate::{
    LogLineData,
    LogWindow
};

pub struct GuiReporter {
    pub mutable: Arc<Mutex<GuiReporterMutable>>
}

pub struct GuiReporterMutable {
    pub log_window_weak: Option<Weak<LogWindow>>,
    // TODO: General idea - Maybe we can use a std::sync::mpsc::channel
    // to broadcast reporting/logging from core to ui? That would reduce
    // the lock bottleneck potential, and allow ui to "batch" update with
    // updated content whenever it has time! (and simplify ownership and
    // shared access across threads)
    // See https://doc.rust-lang.org/std/sync/mpsc/index.html
    pub messages: Arc<Vec<ProcessingMessage>>
}

#[derive(Clone)]
pub struct ProcessingMessage {
    pub category: ProcessingMessageCategory,
    pub text: String,
    pub timestamp: DateTime<Local>
}

impl GuiReporter {
    pub fn new() -> GuiReporter {
        GuiReporter  {
            mutable: Arc::new(Mutex::new(GuiReporterMutable::new()))
        }
    }

    pub fn set_log_window(&self, log_window_weak: Option<Weak<LogWindow>>) {
        let mutable_moving = Arc::clone(&self.mutable);

        let mut mutable = mutable_moving.lock().unwrap();

        mutable.log_window_weak = log_window_weak;

        if let Some(log_window_weak) = &mutable.log_window_weak {
            let messages = Arc::clone(&mutable.messages);
            log_window_weak.upgrade_in_event_loop(move |log_window| {
                GuiReporterMutable::update_log_window(log_window, messages);
            }).unwrap();
        }
    }
}

impl GuiReporterMutable {
    pub fn new() -> GuiReporterMutable {
        GuiReporterMutable  {
            log_window_weak: None,
            messages: Arc::new(Vec::new())
        }
    }

    pub fn update_log_window(
        log_window: LogWindow,
        messages: Arc<Vec<ProcessingMessage>>
    ) {
        // TODO: Perform more granular updates by modifing/appending to existing
        // property
        // let messages = log_window.get_messages();

        let log_lines: Vec<LogLineData> = messages
            .iter()
            .map(|message| {
                let text = (&message.text).into();
                let timestamp = message.timestamp.format("%H:%M").to_string().into();

                let category = match message.category {
                    ProcessingMessageCategory::ArchiveProcessing => {
                        SharedString::from("Archive processing")
                    }
                    ProcessingMessageCategory::AudioAnalysis => {
                        SharedString::from("Audio analysis")
                    }
                    ProcessingMessageCategory::AudioProcessing => {
                        SharedString::from("Audio processing")
                    }
                    ProcessingMessageCategory::Cache => {
                        SharedString::from("Cache")
                    }
                    ProcessingMessageCategory::ImageGeneration => {
                        SharedString::from("Image generation")
                    }
                    ProcessingMessageCategory::ImageProcessing => {
                        SharedString::from("Image processing")
                    }
                    ProcessingMessageCategory::Warning => {
                        SharedString::from("Warning")
                    }
                };

                LogLineData {
                    category,
                    text,
                    timestamp
                }
            })
            .collect::<Vec<LogLineData>>();

        let log_lines_model = Rc::new(VecModel::from(log_lines.clone()));

        log_window.set_log_lines(log_lines_model.into());
    }
}

impl Reporter for GuiReporter {
	fn report(
		&self,
		category: ProcessingMessageCategory,
		message: impl Into<String>
	) {
        let mut mutable = self.mutable.lock().unwrap();

        let text = message.into();
        let timestamp = Local::now();

        let message = ProcessingMessage {
            category,
            text,
            timestamp
        };

        let mut new_messages = (*mutable.messages).clone();
        new_messages.push(message);
        mutable.messages = Arc::new(new_messages);

        if let Some(log_window_weak) = &mutable.log_window_weak {
            let messages = Arc::clone(&mutable.messages);
            log_window_weak.upgrade_in_event_loop(move |log_window| {
                GuiReporterMutable::update_log_window(log_window, messages);
            }).unwrap();
        }
    }
}
