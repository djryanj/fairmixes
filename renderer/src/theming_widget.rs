// SPDX-FileCopyrightText: 2025-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_core::{
    ProcTheme,
    ProcThemePaint,
    ThemeBase
};

use crate::Build;

fn theme_vars(paint_option: &Option<ProcThemePaint>) -> String {
    let paint = match paint_option {
        Some(paint) => paint,
        None => &ProcThemePaint::default()
    };

    let accent_brightening = &paint.accent_brightening;
    let accent_chroma = match &paint.accent_chroma {
        Some(chroma) => chroma.to_string(),
        None => String::from("null")
    };
    let accent_hue = match paint.accent_hue {
        Some(hue) => hue.to_string(),
        None => String::from("null")
    };
    let background_alpha = &paint.background_alpha;
    let base_chroma = &paint.base_chroma;
    let base_hue = paint.base_hue;
    let dynamic_range = paint.dynamic_range;

    formatdoc!(r#"
        {{
            'accent_brightening': {accent_brightening},
            'accent_chroma': {accent_chroma},
            'accent_hue': {accent_hue},
            'background_alpha': {background_alpha},
            'base_chroma': {base_chroma},
            'base_hue': {base_hue},
            'dynamic_range': {dynamic_range}
        }}
    "#)
}

pub fn theming_widget(
    build: &Build,
    theme: &ProcTheme
) -> String {
    let dark = theme_vars(&theme.dark);
    let light = theme_vars(&theme.light);

    let build_invocation_time = build.invocation_time;
    let stylesheet_filename = theme.stylesheet_filename();

    let dark_theme_params = ThemeBase::Dark.params().print_js("DARK_THEME");
    let light_theme_params = ThemeBase::Light.params().print_js("LIGHT_THEME");

    let mut script = formatdoc!(r#"
        const BUILD_OPTIONS = {{
            buildInvocationTime: '{build_invocation_time}',
            dark: {dark},
            light: {light},
            stylesheetFilename: '{stylesheet_filename}'
        }};
        {dark_theme_params}
        {light_theme_params}
    "#);

    script.push_str(include_str!("../assets/theming_widget.js"));

    formatdoc!(r#"
        <div class="theming_widget advanced">
            <div class="levels">
                <div class="beam"></div>
                <div class="level" data-name="bg_1">
                    <div>bg-1</div>
                </div>
                <div class="level" data-name="bg_2">
                    <div>bg-2</div>
                </div>
                <div class="level" data-name="bg_3">
                    <div>bg-3</div>
                </div>
                <div class="level" data-name="bg_mg">
                    <div>bg-mg</div>
                </div>
                <div class="level" data-name="fg_1">
                    <div>fg-1</div>
                </div>
                <div class="level" data-name="fg_2">
                    <div>fg-2</div>
                </div>
                <div class="level" data-name="fg_3">
                    <div>fg-3</div>
                </div>
                <div class="level" data-name="fg_mg">
                    <div>fg-mg</div>
                </div>
                <div class="level" data-name="mg">
                    <div>mg</div>
                </div>
            </div>
            <div class="palette">
                <div class="tone">
                    <span>bg-acc</span>
                    <div style="background: var(--bg-acc);"></div>
                    <div class="monochrome" data-name="bg_acc"></div>
                </div>
                <div class="tone">
                    <span>mg-acc</span>
                    <div style="background: var(--mg-acc);"></div>
                    <div class="monochrome" data-name="mg_acc"></div>
                </div>
                <div class="tone">
                    <span>bg-1</span>
                    <div style="background: var(--bg-1);"></div>
                    <div class="monochrome" data-name="bg_1"></div>
                </div>
                <div class="tone">
                    <span>bg-2</span>
                    <div style="background: var(--bg-2);"></div>
                    <div class="monochrome" data-name="bg_2"></div>
                </div>
                <div class="tone">
                    <span>bg-3</span>
                    <div style="background: var(--bg-3);"></div>
                    <div class="monochrome" data-name="bg_3"></div>
                </div>
                <div class="tone">
                    <span>bg-mg</span>
                    <div style="background: var(--bg-mg);"></div>
                    <div class="monochrome" data-name="bg_mg"></div>
                </div>
                <div class="tone">
                    <span>mg</span>
                    <div style="background: var(--mg);"></div>
                    <div class="monochrome" data-name="mg"></div>
                </div>
                <div class="tone">
                    <span>fg-mg</span>
                    <div style="background: var(--fg-mg);"></div>
                    <div class="monochrome" data-name="fg_mg"></div>
                </div>
                <div class="tone">
                    <span>fg-3</span>
                    <div style="background: var(--fg-3);"></div>
                    <div class="monochrome" data-name="fg_3"></div>
                </div>
                <div class="tone">
                    <span>fg-2</span>
                    <div style="background: var(--fg-2);"></div>
                    <div class="monochrome" data-name="fg_2"></div>
                </div>
                <div class="tone">
                    <span>fg-1</span>
                    <div style="background: var(--fg-1);"></div>
                    <div class="monochrome" data-name="fg_1"></div>
                </div>
            </div>
            <div class="controls">
                <textarea class="manifest" readonly></textarea>
            </div>
        </div>
        <script>{script}</script>
    "#)
}
