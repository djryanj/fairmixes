<!--
    SPDX-FileCopyrightText: 2023-2026 Simon Repp
    SPDX-License-Identifier: CC0-1.0
-->

# Command-line arguments

Consult `faircamp --help` for the most up-to-date information on available
arguments.

Here's a glimpse at some particularly interesting ones:

- `--build-dir <BUILD_DIR>` Override build directory (default is .faircamp_build/ inside the site directory). **Pay close attention where you point this to - this directory is wiped during the build process (!)**
- `--cache-dir <CACHE_DIR>` Override cache directory (default is .faircamp_cache/ inside the site directory). **Pay close attention where you point this to - this directory is wiped during the build process (!)**
- `--debug` Print debug information for the site (no build is performed)
- `--docs` Opens the faircamp docs in your browser, does not do anything else
- `--export-tree <JSON_FILE>` Experimental: Build, precompute and export the "data tree" of the faircamp site to the specified JSON file
- `--ignore-errors` By default, a build is interrupted when there are errors (e.g. invalid manifest options). With this option the build continues anyway when there are errors. Note that some critical errors can not be ignored (permalink conflicts, notably).
- `--migrate` Migrate the site directory from the Faircamp 1.x to the Faircamp 2.x format
- `--no-clean-urls` Override the `site.clean_urls` setting inside the site manifest to generate the page with full internal links, e.g. "/my-album/index.html" instead of "/my-album/". Can be used e.g. to create archivable builds in a backup script.
- `--preview` Locally previews the build in the browser after the build is finished (spins up an http server if the site uses clean urls)
- `--preview-ip` Can be set in conjunction with --preview to manually configure the ip used by the preview server (otherwise faircamp chooses 127.0.0.1 on its own)
- `--preview-port` Can be set in conjunction with --preview to manually configure the port used by the preview server (otherwise faircamp chooses an available port on its own)
- `--render-tree <JSON_FILE>` Experimental: Render a faircamp site based on the provided "data tree" in the specified JSON file (this bypasses the site directory as input entirely) 
- `--theming-widget` Injects a small widget into the page which allows you to interactively explore different theme color configurations
