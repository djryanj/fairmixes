// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_version::VERSION_WITH_PATCH_AND_REVISION;

use faircamp_core::ProcTheme;
use faircamp_util::{
    html_escape_outside_attribute,
    trim_scheme_and_trailing_slash
};

use crate::{
    AssetHashes,
    Build,
    RootPrefix
};
use crate::widgets::player_icon_templates;

pub struct EmbedLayout {
    player_script: bool
}

impl EmbedLayout {
    pub fn add_player_script(&mut self) {
        self.player_script = true;
    }

    pub fn new() -> EmbedLayout {
        EmbedLayout {
            player_script: false
        }
    }

    pub fn render(
        &self,
        body: &str,
        build: &Build,
        link_url: &str,
        root_prefix: RootPrefix,
        theme: &ProcTheme,
        title: &str
    ) -> String {
        let locale = &build.locale;
        let translations = &build.locale.translations;

        let dir_attribute = if locale.text_direction.is_rtl() { r#"dir="rtl""# } else { "" };

        let display_link_url = trim_scheme_and_trailing_slash(link_url);
        let embeds_css_hash = AssetHashes::EMBEDS_CSS;
        let embeds_js_hash = build.asset_hashes.embeds_js.as_ref().unwrap();

        let external_icon = faircamp_icons::external(&translations.external_link);

        let lang = &locale.language_code;

        let theme_css_hash = build.asset_hashes.theme_css
            .get(&theme.stylesheet_filename())
            .unwrap();
        let theme_stylesheet_filename = theme.stylesheet_filename();

        let title_escaped = html_escape_outside_attribute(title);

        let player_script;
        let templates;

        if self.player_script {
            player_script = format!(r#"<script defer src="{root_prefix}embeds.js?{embeds_js_hash}"></script>"#);
            templates = player_icon_templates(translations);
        } else {
            player_script = String::new();
            templates = String::new();
        };

        let t_javascript_is_disabled_listen_at_xxx = translations
            .javascript_is_disabled_listen_at_xxx(
                &format!(r#"<a href="{link_url}">{external_icon} {display_link_url}</a>"#)
            );
        formatdoc!(r#"
            <!DOCTYPE html>
            <html {dir_attribute} lang="{lang}">
                <head>
                    <title>{title_escaped}</title>
                    <meta charset="utf-8">
                    <meta name="generator" content="Faircamp {VERSION_WITH_PATCH_AND_REVISION}">
                    <meta name="robots" content="noindex, nofollow">
                    <meta name="viewport" content="width=device-width, initial-scale=1">
                    <link href="{root_prefix}{theme_stylesheet_filename}?{theme_css_hash}" rel="stylesheet">
                    <link href="{root_prefix}embeds.css?{embeds_css_hash}" rel="stylesheet">
                    {player_script}
                </head>
                <body>
                    <script>document.body.classList.add('js_enabled');</script>
                    <main>
                        {body}
                    </main>
                    <aside class="js_notice">
                        <div>
                            {t_javascript_is_disabled_listen_at_xxx}
                        </div>
                    </aside>
                    {templates}
                </body>
            </html>
        "#)
    }
}
