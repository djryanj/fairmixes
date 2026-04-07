// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::thread;

use chrono::Utc;
use slint::ComponentHandle;

use crate::{
    GuiContext,
    GuiReporter,
    LogWindow
};

pub fn preprocess(gui_context: &Arc<GuiContext<GuiReporter>>) {
    // TODO: Probably not needed, and gui_context above probably can be just a
    // borrow (no arc?)
    let gui_context = Arc::clone(gui_context);

    let invocation_time = Utc::now();

    let log_window = LogWindow::new().unwrap();

    log_window.show().unwrap();

    let log_window_weak = log_window.as_weak();

    // TODO: Log window should probably be singleton (or multiple being registered)
    gui_context.processing.reporter.set_log_window(Some(log_window_weak));

    let site = gui_context.site_ref();

    thread::spawn(move || {
        if let Err(err) = faircamp_core::preprocess(
            invocation_time,
            &gui_context.cache,
            &gui_context.context,
            &gui_context.processing,
            &site
        ) {
            // TODO: Handle preprocess error
            todo!();
        }

        if let Err(err) = gui_context.cache.lock().unwrap().optimize(
            &gui_context.context.cache_dir,
            invocation_time,
            site.cache_optimization(),
            &gui_context.processing
        ) {
            // TODO: Handle preprocess error
            todo!();
        }
    });
}
