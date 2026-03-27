// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::sync::Arc;

use sanitize_filename::sanitize;
use slint::ComponentHandle;

use faircamp_core::Reporter;
use faircamp_util::deduplicate_filename;

use crate::{
    ActiveView,
    CreateCatalog,
    GuiContext,
    SiteWindow,
    WatcherBypass
};

pub fn bind_create_catalog<R: Reporter + 'static>(
    gui_context: &Arc<GuiContext<R>>,
    site_window: &SiteWindow
) {
    // let gui_context_moving = Arc::clone(&gui_context);
    // let site_window_weak = site_window.as_weak();

    site_window.on_create_catalog(move || {
        let create_catalog = CreateCatalog::new().unwrap();

        let create_catalog_weak = create_catalog.as_weak();
        create_catalog.on_cancel_clicked(move || {
            let create_catalog = create_catalog_weak.unwrap();
            create_catalog.hide();
        });

        let create_catalog_weak = create_catalog.as_weak();
        create_catalog.on_ok_clicked(move || {
            let create_catalog = create_catalog_weak.unwrap();
            create_catalog.hide();
        });

        create_catalog.show();
    });
}
