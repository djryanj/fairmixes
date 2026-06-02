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

fn theming_widget(
    build: &Build,
    site: &ProcSite
) -> String {
    // TODO: Restore and follow up
    // let accent_brightening = &catalog.theme.accent_brightening;
    // let accent_chroma = match &catalog.theme.accent_chroma {
    //     Some(chroma) => chroma.to_string(),
    //     None => String::from("null")
    // };
    // let accent_hue = match catalog.theme.accent_hue {
    //     Some(hue) => hue.to_string(),
    //     None => String::from("null")
    // };
    // let background_alpha = &catalog.theme.background_alpha;
    // let base = catalog.theme.base.to_key();
    // let base_chroma = &catalog.theme.base_chroma;
    // let base_hue = catalog.theme.base_hue;
    // let build_invocation_time = build.build_invocation_time;
    // let dynamic_range = catalog.theme.dynamic_range;

    // let mut script = formatdoc!(r#"
    //     const BUILD_OPTIONS = {{
    //         'accent_brightening': {accent_brightening},
    //         'accent_chroma': {accent_chroma},
    //         'accent_hue': {accent_hue},
    //         'background_alpha': {background_alpha},
    //         'base': '{base}',
    //         'base_chroma': {base_chroma},
    //         'base_hue': {base_hue},
    //         'build_invocation_time': '{build_invocation_time}',
    //         'dynamic_range': {dynamic_range}
    //     }};
    // "#);

    // let dark_js = ThemeBase::Dark.vars().print_js("DARK_THEME");
    // let light_js = ThemeBase::Light.vars().print_js("LIGHT_THEME");

    let mut script = String::new();
    let dark_js = String::new();
    let light_js = String::new();

    script.push_str(&dark_js);
    script.push_str(&light_js);
    script.push_str(include_str!("../assets/theming_widget.js"));

    formatdoc!(r#"
        <div class="theming_widget advanced">
            <div class="levels">
                <div class="beam"></div>
                <div class="level" data-name="background_1">
                    <div>bg-1</div>
                </div>
                <div class="level" data-name="background_2">
                    <div>bg-2</div>
                </div>
                <div class="level" data-name="background_3">
                    <div>bg-3</div>
                </div>
                <div class="level" data-name="background_middleground">
                    <div>bg-mg</div>
                </div>
                <div class="level" data-name="foreground_1">
                    <div>fg-1</div>
                </div>
                <div class="level" data-name="foreground_2">
                    <div>fg-2</div>
                </div>
                <div class="level" data-name="foreground_3">
                    <div>fg-3</div>
                </div>
                <div class="level" data-name="foreground_middleground">
                    <div>fg-mg</div>
                </div>
                <div class="level" data-name="middleground">
                    <div>mg</div>
                </div>
            </div>
            <div class="palette">
                <div class="tone">
                    <span>bg-acc</span>
                    <div style="background: var(--bg-acc);"></div>
                    <div class="monochrome" data-name="background_accent"></div>
                </div>
                <div class="tone">
                    <span>mg-acc</span>
                    <div style="background: var(--mg-acc);"></div>
                    <div class="monochrome" data-name="middleground_accent"></div>
                </div>
                <div class="tone">
                    <span>bg-1</span>
                    <div style="background: var(--bg-1);"></div>
                    <div class="monochrome" data-name="background_1"></div>
                </div>
                <div class="tone">
                    <span>bg-2</span>
                    <div style="background: var(--bg-2);"></div>
                    <div class="monochrome" data-name="background_2"></div>
                </div>
                <div class="tone">
                    <span>bg-3</span>
                    <div style="background: var(--bg-3);"></div>
                    <div class="monochrome" data-name="background_3"></div>
                </div>
                <div class="tone">
                    <span>bg-mg</span>
                    <div style="background: var(--bg-mg);"></div>
                    <div class="monochrome" data-name="background_middleground"></div>
                </div>
                <div class="tone">
                    <span>mg</span>
                    <div style="background: var(--mg);"></div>
                    <div class="monochrome" data-name="middleground"></div>
                </div>
                <div class="tone">
                    <span>fg-mg</span>
                    <div style="background: var(--fg-mg);"></div>
                    <div class="monochrome" data-name="foreground_middleground"></div>
                </div>
                <div class="tone">
                    <span>fg-3</span>
                    <div style="background: var(--fg-3);"></div>
                    <div class="monochrome" data-name="foreground_3"></div>
                </div>
                <div class="tone">
                    <span>fg-2</span>
                    <div style="background: var(--fg-2);"></div>
                    <div class="monochrome" data-name="foreground_2"></div>
                </div>
                <div class="tone">
                    <span>fg-1</span>
                    <div style="background: var(--fg-1);"></div>
                    <div class="monochrome" data-name="foreground_1"></div>
                </div>
            </div>
            <div class="controls">
                <textarea class="manifest" readonly></textarea>
            </div>
        </div>
        <script>{script}</script>
    "#)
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
            let faircamp_icon = faircamp_icons::faircamp(None);

            formatdoc!(r#"
                <a class="faircamp_signature" href="https://faircamp.org" target="_blank">
                    {faircamp_icon}
                    <span>Faircamp {VERSION_WITHOUT_PATCH}</span>
                </a>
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
            theming_widget(build, site)
        } else {
            String::new()
        };

        let breadcrumb = match &self.breadcrumb {
            Some(link) => format!(" <span>›</span> {link}"),
            None => String::from("")
        };

        // Add browser script
        // TODO: Probably needs to be become conditional soon

        let browser_js_hash = build.asset_hashes.browser_js.as_ref().unwrap();
        let browser_script = format!(r#"<script defer src="{root_prefix}browser.js?{browser_js_hash}"></script>"#);

        scripts.push(browser_script);

        // Add theme stylesheet

        let theme_css_hash = build.asset_hashes.theme_css.get(&theme.stylesheet_filename()).unwrap();
        let theme_stylesheet_filename = theme.stylesheet_filename();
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

            let copy_icon = faircamp_icons::copy(None);
            let failed_icon = faircamp_icons::failure(&translations.failed);
            let success_icon = faircamp_icons::success(&translations.copied);

            templates.push_str(&format!(r#"
                <template id="copy_icon">
                    {copy_icon}
                </template>
                <template id="failed_icon">
                    {failed_icon}
                </template>
                <template id="success_icon">
                    {success_icon}
                </template>
            "#));
        }

        if self.player_script {
            let player_js_hash = build.asset_hashes.player_js.as_ref().unwrap();
            let player_script = format!(r#"<script defer src="{root_prefix}player.js?{player_js_hash}"></script>"#);

            scripts.push(player_script);

            templates.push_str(&player_icon_templates(translations));
        }

        if self.unlock_script {
            let unlock_js_hash = build.asset_hashes.unlock_js.as_ref().unwrap();
            let unlock_script = format!(r#"<script defer src="{root_prefix}unlock.js?{unlock_js_hash}"></script>"#);

            scripts.push(unlock_script);
        }

        let browse_icon = faircamp_icons::BROWSE;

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

        let close_icon = faircamp_icons::failure(&translations.close);

        let t_browse = &translations.browse;
        let t_javascript_is_disabled_text = &translations.javascript_is_disabled_text;
        let t_search = &translations.search;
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

        formatdoc!(r##"
            <!DOCTYPE html>
            <html {dir_attribute} lang="{language_code}">
                <head>
                    <title>{title_escaped_outside_attribute}</title>
                    <meta charset="utf-8">
                    <meta name="color-scheme" content="{supported_color_schemes}" />
                    <meta name="description" content="{title_escaped_inside_attribute}">
                    <meta name="generator" content="{VERSION_WITH_PATCH_AND_REVISION}">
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
                            <button class="browse">
                                {t_browse}
                                {browse_icon}
                            </button>
                        </header>
                        <main id="content">
                            {body}
                        </main>
                        <footer>
                            <span>
                                <a href="{root_prefix}">{site_title}</a>
                                <button class="browse">{browse_icon} {t_browse}</button>
                                {theme_toggle}
                            </span>
                            {faircamp_signature}
                            {links}
                        </footer>
                    </div>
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
                    {r_theming_widget}
                    <aside class="js_notice">{t_javascript_is_disabled_text}</aside>
                    {templates}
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
