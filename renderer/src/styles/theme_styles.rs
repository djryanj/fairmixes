// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-FileCopyrightText: 2024 James Fenn
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_core::{
    ProcBackgroundAsset,
    ProcTheme,
    ThemeBase,
    ThemeFont
};
use faircamp_util::ffs;
use faircamp_util::url_safe_hash_base64;

use crate::Build;
use crate::background_image_target_filename;

const BARLOW_FONT_FILENAME: &str = "barlow-v12-latin-regular.woff2";
const FALLBACK_FONT_STACK_SANS: &str = r#"-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Oxygen-Sans, Ubuntu, Cantarell, "Helvetica Neue", sans-serif"#;
const FONT_ELEMENTS_SELECTOR: &str = "body, button, input";

enum BackgroundImage<'a> {
    Adaptive {
        dark: Option<&'a ProcBackgroundAsset>,
        light: Option<&'a ProcBackgroundAsset>
    },
    Static(&'a ProcBackgroundAsset)
}

pub fn generate_theme_css(
    build: &mut Build,
    theme: &ProcTheme
) -> Result<(), ffs::Error> {
    let stylesheet_filename = theme.stylesheet_filename();

    if build.asset_hashes.theme_css.contains_key(&stylesheet_filename) {
        return Ok(());
    }

    let font_declaration = match &theme.font {
        ThemeFont::BundledDefault => {
            ffs::write(
                build.dir.join(BARLOW_FONT_FILENAME),
                include_bytes!("../../assets/barlow-v12-latin-regular.woff2")
            )?;

            build.reserve_filename(BARLOW_FONT_FILENAME);

            formatdoc!(r#"
                @font-face {{
                    font-display: fallback;
                    font-family: 'Barlow';
                    font-style: normal;
                    font-weight: 400;
                    src: local('Barlow'), url('{BARLOW_FONT_FILENAME}') format('woff2');
                }}
                {FONT_ELEMENTS_SELECTOR} {{ font-family: 'Barlow', {FALLBACK_FONT_STACK_SANS}; }}
            "#)
        }
        ThemeFont::SystemMono => {
            format!(r#"{FONT_ELEMENTS_SELECTOR} {{ font-family: SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", "Courier New", monospace; }}"#)
        }
        ThemeFont::SystemSans => {
            format!(r#"{FONT_ELEMENTS_SELECTOR} {{ font-family: {FALLBACK_FONT_STACK_SANS}; }}"#)
        }
        ThemeFont::SystemSerif => {
            format!(r#"{FONT_ELEMENTS_SELECTOR} {{ font-family: serif; }}"#)
        }
    };

    let mut css = generate_vars(theme);

    css.push_str(&font_declaration);

    let mut add_background_override = |background_image| {
        let display;
        let url;

        let background_image_url = |background_image| {
            format!("url({})", background_image_target_filename(background_image))
        };

        match background_image {
            BackgroundImage::Adaptive { dark, light } => {
                if let Some(dark) = dark {
                    if let Some(light) = light {
                        let dark_url = background_image_url(dark);
                        let light_url = background_image_url(light);

                        url = format!("var(--dark, {dark_url}) var(--light, {light_url})");
                    } else {
                        url = background_image_url(dark);
                    }
                } else {
                    let light = light.as_ref().unwrap();
                    url = background_image_url(light);
                }

                let display_dark = if dark.is_some() { "block" } else { "none" };
                let display_light = if light.is_some() { "block" } else { "none" };

                display = format!("var(--dark, {display_dark}) var(--light, {display_light})");
            }
            BackgroundImage::Static(background_image) => {
                display = String::from("block");
                url = background_image_url(background_image);
            }
        }

        // We are using a pseudo-element floating behind all other page content
        // to display the background image. A more straight-forward way would
        // be to use "fixed" background positioning on body itself, but Apple
        // is seemingly not willing to implement/support this standard in their
        // Safari browser, leaving us stuck with this work-around.
        // See e.g. https://stackoverflow.com/questions/26372127/background-fixed-no-repeat-not-working-on-mobile
        let background_override = formatdoc!("
            body::before {{
                --bg-url: {url};
                background: linear-gradient(var(--bg-overlay), var(--bg-overlay)), var(--bg-url) center / cover;
                content: '';
                display: {display};
                height: 100vh;
                left: 0;
                position: fixed;
                top: 0;
                width: 100vw;
                z-index: -1;
            }}
        ");

        css.push_str(&background_override);
    };

    if let Some(dark_paint) = &theme.dark {
        if let Some(light_paint) = &theme.light {
            if
                dark_paint.background_image.is_some() ||
                light_paint.background_image.is_some()
            {
                let adaptive_background_image = BackgroundImage::Adaptive {
                    dark: dark_paint.background_image.as_ref(),
                    light: light_paint.background_image.as_ref()
                };

                add_background_override(adaptive_background_image);
            }
        } else {
            if let Some(dark_background_image) = &dark_paint.background_image {
                let static_background_image = BackgroundImage::Static(dark_background_image);
                add_background_override(static_background_image);
            }
        }
    } else {
        let light_paint = &theme.light.as_ref().unwrap();

        if let Some(light_background_image) = &light_paint.background_image {
            let static_background_image = BackgroundImage::Static(light_background_image);
            add_background_override(static_background_image);
        }
    };

    build.asset_hashes.theme_css.insert(stylesheet_filename.clone(), url_safe_hash_base64(&css));

    ffs::write(
        build.dir.join(&stylesheet_filename),
        css
    )?;

    build.reserve_filename(stylesheet_filename);

    Ok(())
}

fn generate_vars(theme: &ProcTheme) -> String {
    let cover_border_radius;
    let ul_list_style_type;

    if theme.round_corners {
        cover_border_radius = ".8rem";
        ul_list_style_type = "disc";
    } else {
        cover_border_radius = "0";
        ul_list_style_type = "square";
    };


    let theme_vars = if let Some(dark_paint) = &theme.dark {
        if let Some(light_paint) = &theme.light {
            let light_vars_hsl = ProcTheme::print_light_vars_hsl(light_paint);

            let dark_vars_oklch = ProcTheme::print_vars_oklch(
                ThemeBase::Dark,
                dark_paint,
                "dark-"
            );

            let light_vars_oklch = ProcTheme::print_vars_oklch(
                ThemeBase::Light,
                light_paint,
                "light-"
            );

            // In our theming we use the "space toggle" trick as a light-dark() function
            // with wider support across browsers, e.g.:
            //
            // 1. --dark: initial;
            // 2. --light: ;
            // 3. color: var(--dark, #000) var(--light, #fff);
            //
            // ... which resolves to "color: #000;" (and vice versa)
            //
            // In the interest of readability we mask the space toggle internals using
            // the ON/OFF constants below.
            //
            // For in-depth context on this trick see e.g.:
            // - https://kosalab.dev/posts/no-duplication-css-theming
            // - https://lea.verou.me/blog/2020/10/the-var-space-hack-to-toggle-multiple-values-with-one-custom-property/
            const ON: &str = "initial";
            const OFF: &str = " ";

            let bg_overlay = if
                dark_paint.background_image.is_some() ||
                light_paint.background_image.is_some()
            {
                format!("--bg-overlay: var(--dark, var(--dark-bg-overlay)) var(--light, var(--light-bg-overlay));")
            } else {
                String::new()
            };

            formatdoc!(r#"
                body {{ color-scheme: light dark; }}
                @media (prefers-color-scheme: dark) {{
                    body:not([data-pinned-theme]) {{
                        --dark: {ON};
                        --light: {OFF};
                    }}
                }}
                @media (prefers-color-scheme: light) {{
                    body:not([data-pinned-theme]) {{
                        --dark: {OFF};
                        --light: {ON};
                    }}
                }}
                body[data-pinned-theme="dark"] {{
                    color-scheme: dark;
                    --dark: {ON};
                    --light: {OFF};
                }}
                body[data-pinned-theme="light"] {{
                    color-scheme: light;
                    --dark: {OFF};
                    --light: {ON};
                }}
                body {{
                    {light_vars_hsl}
                }}
                @supports (color: oklch(0% 0% 0)) {{
                    body {{
                        {dark_vars_oklch}
                        {light_vars_oklch}
                        {bg_overlay}
                        --bg-1: var(--dark, var(--dark-bg-1)) var(--light, var(--light-bg-1));
                        --bg-1-90: var(--dark, var(--dark-bg-1-90)) var(--light, var(--light-bg-1-90));
                        --bg-1-overlay: var(--dark, var(--dark-bg-1-overlay)) var(--light, var(--light-bg-1-overlay));
                        --bg-2: var(--dark, var(--dark-bg-2)) var(--light, var(--light-bg-2));
                        --bg-2-overlay: var(--dark, var(--dark-bg-2-overlay)) var(--light, var(--light-bg-2-overlay));
                        --bg-3: var(--dark, var(--dark-bg-3)) var(--light, var(--light-bg-3));
                        --bg-acc: var(--dark, var(--dark-bg-acc)) var(--light, var(--light-bg-acc));
                        --bg-acc-overlay: var(--dark, var(--dark-bg-acc-overlay)) var(--light, var(--light-bg-acc-overlay));
                        --bg-mg: var(--dark, var(--dark-bg-mg)) var(--light, var(--light-bg-mg));
                        --fg-1: var(--dark, var(--dark-fg-1)) var(--light, var(--light-fg-1));
                        --fg-1-focus: var(--dark, var(--dark-fg-1-focus)) var(--light, var(--light-fg-1-focus));
                        --fg-1-veil: var(--dark, var(--dark-fg-1-veil)) var(--light, var(--light-fg-1-veil));
                        --fg-2: var(--dark, var(--dark-fg-2)) var(--light, var(--light-fg-2));
                        --fg-3: var(--dark, var(--dark-fg-3)) var(--light, var(--light-fg-3));
                        --fg-3-focus: var(--dark, var(--dark-fg-3-focus)) var(--light, var(--light-fg-3-focus));
                        --fg-acc: var(--dark, var(--dark-fg-acc)) var(--light, var(--light-fg-acc));
                        --fg-mg: var(--dark, var(--dark-fg-mg)) var(--light, var(--light-fg-mg));
                        --mg: var(--dark, var(--dark-mg)) var(--light, var(--light-mg));
                        --mg-acc: var(--dark, var(--dark-mg-acc)) var(--light, var(--light-mg-acc));
                        --mg-acc-overlay: var(--dark, var(--dark-mg-acc-overlay)) var(--light, var(--light-mg-acc-overlay));
                    }}
                }}
            "#)
        } else {
            let vars_hsl = ProcTheme::print_light_vars_hsl(dark_paint);
            let vars_oklch = ProcTheme::print_vars_oklch(
                ThemeBase::Dark,
                dark_paint,
                ""
            );

            formatdoc!(r#"
                body {{
                    {vars_hsl}
                }}
                @supports (color: oklch(0% 0% 0)) {{
                    body {{
                        {vars_oklch}
                    }}
                }}
            "#)
        }
    } else {
        let light_paint = &theme.light.as_ref().unwrap();

        let vars_hsl = ProcTheme::print_light_vars_hsl(light_paint);
        let vars_oklch = ProcTheme::print_vars_oklch(
            ThemeBase::Light,
            light_paint,
            ""
        );

        formatdoc!(r#"
            body {{
                {vars_hsl}
            }}
            @supports (color: oklch(0% 0% 0)) {{
                body {{
                    {vars_oklch}
                }}
            }}
        "#)
    };

    formatdoc!(r#"
        :root {{
            --cover-border-radius: {cover_border_radius};
            --ul-list-style-type: {ul_list_style_type};
        }}
        {theme_vars}
    "#)
}
