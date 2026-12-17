// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_core::{
    ProcFeeds,
    ProcSite,
    ProcSiteMetadata,
    ProcSiteMetadataToken,
    ProcTheme
};
use faircamp_util::{
    html_escape_inside_attribute,
    html_escape_outside_attribute
};
use faircamp_version::{VERSION_WITHOUT_PATCH, VERSION_WITH_PATCH_AND_REVISION};

use crate::{
    AssetHashes,
    Build,
    OpenGraphMeta,
    Prefix,
    RootPrefix
};
use crate::favicon;
use crate::feeds;
use crate::paths::index_suffix;
use crate::theming_widget::theming_widget;
use crate::widgets::player_icon_templates;

pub struct Layout {
    breadcrumb: Option<String>,
    /// If true we inject a script tag for clipboard.js into the head of the
    /// page and append templates for icons (copy/failed/success) used at
    /// runtime to the end of the page.
    clipboard_script: bool,
    /// If true we inject noindex/nofollow meta into the head of the page
    no_indexing: bool,
    opengraph_meta: Option<OpenGraphMeta>,
    /// If true we inject a script tag for player.js into the head of the page
    /// and append templates for icons (loading/pause/play) used at runtime
    /// to the end of the page.
    player_script: bool,
    /// Custom page markup that should be appended to the bottom of the body
    /// because it is not initially visible anyhow (templates, modal dialogs
    /// and such)
    trailing_content: Vec<String>,
    /// If true we inject a script tag for unlock.js into the head of the page
    unlock_script: bool
}

pub enum RelatedFeeds<'a> {
    Available {
        feeds: &'a ProcFeeds,
        prefix: Prefix<'a>
    },
    NotAvailable
}

pub fn render_site_metadata(
    root_prefix: RootPrefix,
    site_meta: &ProcSiteMetadata
) -> String {
    site_meta.tokens
        .iter()
        .map(|token| {
            match token {
                ProcSiteMetadataToken::SiteAsset { filename, hash } => {
                    format!("{root_prefix}{filename}?{hash}")
                }
                ProcSiteMetadataToken::Markup(markup) => markup.clone()
            }
        })
        .collect::<Vec<String>>()
        .join("")
}

impl Layout {
    pub fn add_breadcrumb(&mut self, breadcrumb: String) {
        self.breadcrumb = Some(breadcrumb);
    }

    pub fn add_clipboard_script(&mut self) {
        self.clipboard_script = true;
    }

    pub fn add_opengraph_meta(&mut self, opengraph_meta: OpenGraphMeta) {
        self.opengraph_meta = Some(opengraph_meta);
    }

    pub fn add_player_script(&mut self) {
        self.player_script = true;
    }

    pub fn add_trailing_content(&mut self, html: String) {
        self.trailing_content.push(html);
    }

    pub fn add_unlock_script(&mut self) {
        self.unlock_script = true;
    }

    pub fn new() -> Layout {
        Layout {
            breadcrumb: None,
            clipboard_script: false,
            no_indexing: false,
            opengraph_meta: None,
            player_script: false,
            trailing_content: Vec::new(),
            unlock_script: false
        }
    }

    /// For pages that should not be indexed by crawlers (search engines
    /// etc.), call this method on the layout, this adds a noindex and
    /// nofollow meta tag for crawlers.
    pub fn no_indexing(&mut self) {
        self.no_indexing = true;
    }

    pub fn render(
        &self,
        body: &str,
        build: &Build,
        related_feeds: RelatedFeeds,
        root_prefix: RootPrefix,
        site: &ProcSite,
        theme: &ProcTheme,
        title: &str
    ) -> String {
        let index_suffix = index_suffix(site);
        let mut templates = String::new();

        let locale = &build.locale;
        let language_code = &locale.language_code;
        let translations = &locale.translations;

        let mut extra_meta = String::new();
        let mut scripts = Vec::new();
        let mut stylesheets = Vec::new();

        let mut add_extra_meta = |tags: &str| {
            extra_meta.push_str(tags);
            extra_meta.push('\n');
        };

        if site.base_url.is_some() {
            if let RelatedFeeds::Available { feeds, prefix } = related_feeds {
                if feeds.any_requested() {
                    let feed_tags = feeds::meta_link_tags(
                        feeds,
                        prefix,
                        translations
                    );

                    add_extra_meta(&feed_tags);
                }
            }
        }

        let dir_attribute = if locale.text_direction.is_rtl() { r#"dir="rtl""# } else { "" };

        let faircamp_signature = if site.faircamp_signature {
            let fairmixes_icon = faircamp_icons::fairmixes();

            formatdoc!(r#"
                <span class="faircamp_signature">
                    <a href="https://github.com/djryanj/fairmixes" target="_blank">
                        {fairmixes_icon}
                        <span>fairmixes</span>
                    </a>
                    <a class="based_on" href="https://faircamp.org" target="_blank">based on Faircamp {VERSION_WITHOUT_PATCH}</a>
                </span>
            "#)
        } else {
            String::new()
        };

        let links = if site.links.is_empty() {
            String::new()
        } else {
            let r_links = site.links
                .iter()
                .map(|link| {
                    let e_label = html_escape_outside_attribute(link.label());
                    let target = &link.target;

                    if link.anchor {
                        format!(r#"<a href="{target}">{e_label}</a>"#)
                    } else {
                        let target_blank = if let Some(base_url) = &site.base_url {
                            if target.starts_with(base_url.without_trailing_slash()) {
                                ""
                            } else {
                                // We hint at opening external urls in a new tab
                                r#"target="_blank""#
                            }
                        } else {
                            // If we don't know the url of the generated site
                            // we don't make any assumptions about what could
                            // be an external url and add no target="_blank"
                            // hint.
                            ""
                        };

                        format!(r#"<a href="{target}" {target_blank}>{e_label}</a>"#)
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");

            formatdoc!(r#"
                <div>
                    {r_links}
                </div>
            "#)
        };

        let r_theming_widget = if build.theming_widget {
            theming_widget(build, theme)
        } else {
            String::new()
        };

        let breadcrumb = match &self.breadcrumb {
            Some(link) => format!(" <span>›</span> {link}"),
            None => String::from("")
        };

        // Conditionally add browser

        let browser;
        let browse_button_footer;
        let browse_button_header;

        if site.browser_required() {
            let close_icon = faircamp_icons::failure(&translations.close);
            let t_search = &translations.search;

            browser = formatdoc!(r#"
                <div id="browser" data-root-prefix="{root_prefix}">
                    <div>
                        <input autocomplete="off" placeholder="{t_search}" type="search">
                        <div role="status"></div>
                        <div id="results"></div>
                    </div>
                    <button>
                        {close_icon}
                    </button>
                </div>
            "#);

            let browse_icon = faircamp_icons::BROWSE;
            let t_browse = &translations.browse;

            browse_button_footer = formatdoc!(r#"
                <button class="browse">
                    {t_browse}
                    {browse_icon}
                </button>
            "#);

            browse_button_header = formatdoc!(r#"
                <button class="browse">
                    {t_browse}
                    {browse_icon}
                </button>
            "#);

            // Add browser script

            let browser_js_hash = build.asset_hashes.browser_js.as_ref().unwrap();
            let browser_script = format!(r#"<script defer src="{root_prefix}browser.js?{browser_js_hash}"></script>"#);

            scripts.push(browser_script);
        } else {
            browser = String::new();
            browse_button_footer = String::new();
            browse_button_header = String::new();
        }

        // Add theme stylesheet

        let theme_stylesheet_filename = theme.stylesheet_filename();

        let theme_css_hash = build.asset_hashes.theme_css.get(&theme_stylesheet_filename).unwrap();
        let theme_stylesheet = format!(r#"<link href="{root_prefix}{theme_stylesheet_filename}?{theme_css_hash}" rel="stylesheet">"#);

        stylesheets.push(theme_stylesheet);

        // Add site stylesheet

        let site_css_hash = build.asset_hashes.site_css.as_ref().unwrap();
        let site_stylesheet = format!(r#"<link href="{root_prefix}site.css?{site_css_hash}" rel="stylesheet">"#);

        stylesheets.push(site_stylesheet);

        if self.clipboard_script {
            let clipboard_js_hash = AssetHashes::CLIPBOARD_JS;
            let clipboard_script = format!(r#"<script defer src="{root_prefix}clipboard.js?{clipboard_js_hash}"></script>"#);

            scripts.push(clipboard_script);

            let mut template = |id, icon| {
                templates.push_str(&format!(r#"<template id="{id}">{icon}</template>"#));
            };

            template("copy_icon", faircamp_icons::copy(None));
            template("failed_icon", faircamp_icons::failure(&translations.failed));
            template("success_icon", faircamp_icons::success(&translations.copied));
        }

        if self.player_script {
            let player_js_hash = build.asset_hashes.player_js.as_ref().unwrap();
            let player_script = format!(r#"<script defer src="{root_prefix}player.js?{player_js_hash}"></script>"#);

            scripts.push(player_script);

            templates.push_str(&player_icon_templates(translations));
        }

        {
            let offline_js_hash = build.asset_hashes.offline_js.as_ref().unwrap();
            let offline_script = format!(r#"<script defer src="{root_prefix}offline.js?{offline_js_hash}"></script>"#);

            scripts.push(offline_script);
            add_extra_meta(&format!(r#"<link href="{root_prefix}manifest.webmanifest" rel="manifest">"#));
        }

        if self.unlock_script {
            let unlock_js_hash = build.asset_hashes.unlock_js.as_ref().unwrap();
            let unlock_script = format!(r#"<script defer src="{root_prefix}unlock.js?{unlock_js_hash}"></script>"#);

            scripts.push(unlock_script);
        }

        let site_title = html_escape_outside_attribute(&site.title);

        if self.no_indexing {
            add_extra_meta(r#"<meta name="robots" content="noindex, nofollow">"#);
        }

        if site.favicon {
            let favicon_tags = favicon::header_tags(root_prefix);
            add_extra_meta(&favicon_tags);
        }

        let faircamp_icon = faircamp_icons::faircamp(Some("Faircamp"));

        if let Some(meta) = &self.opengraph_meta {
            let opengraph_tags = meta.tags(site, language_code);
            add_extra_meta(&opengraph_tags);
        }

        let title_escaped_outside_attribute = html_escape_outside_attribute(title);

        // TODO: We are currently using the title for the meta description content (too),
        //       which is not ideal - this could rather be something specific to the
        //       page, e.g. the synopsis, and maybe we should leave it out if we don't
        //       have anything to add to the title anyway? (that's in <title> already)
        let title_escaped_inside_attribute = html_escape_inside_attribute(title);

        let t_javascript_is_disabled_text = &translations.javascript_is_disabled_text;
        let t_skip_to_main_content = &translations.skip_to_main_content;

        // User-supplied site metadata is appended last in order to guarantee
        // its precendence when overriding (e.g.) native styles.
        if let Some(site_metadata) = &site.site_metadata {
            let meta_tags = render_site_metadata(root_prefix, &site_metadata);
            add_extra_meta(&meta_tags);
        }

        let supported_color_schemes;
        let theme_toggle;

        if theme.dark.is_some() && theme.light.is_some() {
            // Technically the order indicates a preference - which we don't
            // have/don't know about - but the user's preference (where available)
            // overrides that anyway.
            // (see https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name/color-scheme#light)
            supported_color_schemes = "light dark";

            let adaptive_theme_js_hash = AssetHashes::ADAPTIVE_THEME_JS;

            // TODO: Split this into inlined js that immediately executes
            // (= reapplying a pinned theme as fast as possible to avoid
            // flashes of browser default colors) and the parts that can be
            // lazily applied (e.g. binding the theme toggle handlers).
            let adaptive_theme_script = format!(r#"<script defer src="{root_prefix}adaptive_theme.js?{adaptive_theme_js_hash}"></script>"#);

            scripts.push(adaptive_theme_script);

            let adaptive_theme_css_hash = AssetHashes::ADAPTIVE_THEME_CSS;
            let adaptive_theme_stylesheet = format!(r#"<link href="{root_prefix}adaptive_theme.css?{adaptive_theme_css_hash}" rel="stylesheet">"#);

            stylesheets.push(adaptive_theme_stylesheet);

            let dark_icon = faircamp_icons::DARK;
            let light_icon = faircamp_icons::LIGHT;

            let t_darken = &translations.darken;
            let t_lighten = &translations.lighten;
            theme_toggle = formatdoc!(r#"
                <div class="theme_toggles">
                    <button class="theme_toggle toggle_dark">{dark_icon} {t_darken}</button>
                    <button class="theme_toggle toggle_light">{light_icon} {t_lighten}</button>
                </div>
            "#);
        } else {
            // TODO: The dark/light implementation as two Option properties
            // (which theoretically would allow for a nonsensical state where
            // both dark and light are None) is suboptimal, maybe we can
            // switch to an enum again? (note that there was a reason to pick
            // two Options, but it might not be as important after all?)
            supported_color_schemes = match theme.dark.is_some() {
                true => "dark",
                false => "light"
            };

            theme_toggle = String::new();
        }

        let scripts = scripts.join("\n");
        let stylesheets = stylesheets.join("\n");

        let trailing_content = self.trailing_content.join("\n");

        formatdoc!(r##"
            <!DOCTYPE html>
            <html {dir_attribute} lang="{language_code}">
                <head>
                    <title>{title_escaped_outside_attribute}</title>
                    <meta charset="utf-8">
                    <meta name="color-scheme" content="{supported_color_schemes}">
                    <meta name="description" content="{title_escaped_inside_attribute}">
                    <meta name="generator" content="Faircamp {VERSION_WITH_PATCH_AND_REVISION}">
                    <meta name="viewport" content="width=device-width, initial-scale=1">
                    {stylesheets}
                    {scripts}
                    {extra_meta}
                </head>
                <body>
                    <script>document.body.classList.add('js_enabled');</script>
                    <a class="skip_to_content" href="#content">{t_skip_to_main_content}</a>
                    <div class="layout">
                        <header>
                            <div>
                                <a id="logo" href="{root_prefix}.{index_suffix}">
                                    {faircamp_icon}
                                    <span>{site_title}</span>
                                </a>
                                {breadcrumb}
                            </div>
                            {browse_button_header}
                        </header>
                        <main id="content">
                            {body}
                        </main>
                        <footer>
                            <span>
                                <a href="{root_prefix}.{index_suffix}">{site_title}</a>
                                {browse_button_footer}
                                {theme_toggle}
                            </span>
                            {faircamp_signature}
                            {links}
                        </footer>
                    </div>
                    {browser}
                    {r_theming_widget}
                    <aside class="js_notice">{t_javascript_is_disabled_text}</aside>
                    {templates}
                    {trailing_content}
                </body>
            </html>
        "##)
    }
}

impl<'a> RelatedFeeds<'a> {
    pub fn available(
        feeds: &'a ProcFeeds,
        prefix: Prefix<'a>
    ) -> RelatedFeeds<'a> {
        RelatedFeeds::Available {
            feeds,
            prefix
        }
    }
}
