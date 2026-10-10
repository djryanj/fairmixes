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
        const BUILD_SETTINGS = {{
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
                <div class="level" data-name="b1">
                    <div>b1</div>
                </div>
                <div class="level" data-name="b2">
                    <div>b2</div>
                </div>
                <div class="level" data-name="b3">
                    <div>b3</div>
                </div>
                <div class="level" data-name="b_m">
                    <div>b-m</div>
                </div>
                <div class="level" data-name="f1">
                    <div>f1</div>
                </div>
                <div class="level" data-name="f2">
                    <div>f2</div>
                </div>
                <div class="level" data-name="f3">
                    <div>f3</div>
                </div>
                <div class="level" data-name="f_m">
                    <div>f-m</div>
                </div>
                <div class="level" data-name="m">
                    <div>m</div>
                </div>
            </div>
            <div class="palette">
                <div class="tone">
                    <span>b-acc</span>
                    <div style="background: var(--b-acc);"></div>
                    <div class="monochrome" data-name="b_acc"></div>
                </div>
                <div class="tone">
                    <span>m-acc</span>
                    <div style="background: var(--m-acc);"></div>
                    <div class="monochrome" data-name="m_acc"></div>
                </div>
                <div class="tone">
                    <span>b1</span>
                    <div style="background: var(--b1);"></div>
                    <div class="monochrome" data-name="b1"></div>
                </div>
                <div class="tone">
                    <span>b2</span>
                    <div style="background: var(--b2);"></div>
                    <div class="monochrome" data-name="b2"></div>
                </div>
                <div class="tone">
                    <span>b3</span>
                    <div style="background: var(--b3);"></div>
                    <div class="monochrome" data-name="b3"></div>
                </div>
                <div class="tone">
                    <span>b-m</span>
                    <div style="background: var(--b-m);"></div>
                    <div class="monochrome" data-name="b_m"></div>
                </div>
                <div class="tone">
                    <span>m</span>
                    <div style="background: var(--m);"></div>
                    <div class="monochrome" data-name="m"></div>
                </div>
                <div class="tone">
                    <span>f-m</span>
                    <div style="background: var(--f-m);"></div>
                    <div class="monochrome" data-name="f_m"></div>
                </div>
                <div class="tone">
                    <span>f3</span>
                    <div style="background: var(--f3);"></div>
                    <div class="monochrome" data-name="f3"></div>
                </div>
                <div class="tone">
                    <span>f2</span>
                    <div style="background: var(--f2);"></div>
                    <div class="monochrome" data-name="f2"></div>
                </div>
                <div class="tone">
                    <span>f1</span>
                    <div style="background: var(--f1);"></div>
                    <div class="monochrome" data-name="f1"></div>
                </div>
            </div>
            <div class="controls">
                <textarea class="manifest" readonly></textarea>
            </div>
        </div>
        <script>{script}</script>
    "#)
}
