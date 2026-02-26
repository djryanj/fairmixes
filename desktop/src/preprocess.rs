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

    let catalog = gui_context.catalog_ref();

    thread::spawn(move || {
        // TODO: This bubbles up a potential io::Error now. We should specifically
        // handle this condition instead of just .unwrap()-ing it.
        faircamp_core::preprocess(
            invocation_time,
            &gui_context.cache,
            &catalog,
            &gui_context.context,
            &gui_context.processing
        ).unwrap();

        gui_context.cache.lock().unwrap().optimize(
            &gui_context.context.cache_dir,
            invocation_time,
            catalog.cache_optimization,
            &gui_context.processing
        );
    });
}
