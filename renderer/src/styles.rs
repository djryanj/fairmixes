// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-FileCopyrightText: 2024 James Fenn
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_core::{
    ProcRelease,
    ProcSite,
    ProcTheme,
    ThemeBase,
    ThemeFont
};
use faircamp_util::ffs;
use faircamp_util::url_safe_hash_base64;

use crate::Build;

const BARLOW_FONT_FILENAME: &str = "barlow-v12-latin-regular.woff2";

const EMBEDS_CSS: &str = include_str!(env!("FAIRCAMP_EMBEDS_CSS"));
const EMBEDS_CSS_FILENAME: &str = "embeds.css";

const THEMING_WIDGET_CSS: &str = include_str!(env!("FAIRCAMP_THEMING_WIDGET_CSS"));

const SITE_CSS: &str = include_str!(env!("FAIRCAMP_SITE_CSS"));
const SITE_CSS_FILENAME: &str = "site.css";

const FALLBACK_FONT_STACK_SANS: &str = r#"-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Oxygen-Sans, Ubuntu, Cantarell, "Helvetica Neue", sans-serif"#;
const FONT_ELEMENTS_SELECTOR: &str = "body, button, input";

pub fn generate(
    build: &mut Build,
    site: &ProcSite
) -> Result<(), ffs::Error> {
    if site.embeds_requested() {
        generate_embeds_css(build)?;
    }

    generate_site_css(build)?;

    for artist in &site.artists {
        // TODO: Should this condition be `artist.internal_page && !artist.external_page` ?
        // (If so potentially implement this by merging internal_page and external_page into
        // a single `page: Page::Internal|External(url)` property?)
        if artist.internal_page {
            generate_theme_css(
                build,
                &artist.theme
            )?;
        }
    }

    for catalog in &site.catalogs {
        generate_theme_css(build, &catalog.theme)?;
    }

    for release in &site.releases {
        match release {
            ProcRelease::Multitrack(multitrack) => {
                generate_theme_css(
                    build,
                    &multitrack.theme
                )?;

                for track in &multitrack.tracks {
                    generate_theme_css(
                        build,
                        &track.theme
                    )?;
                }
            }
            ProcRelease::Track(track) => {
                generate_theme_css(
                    build,
                    &track.theme
                )?;
            }
        }
    }

    Ok(())
}

fn generate_embeds_css(
    build: &mut Build
) -> Result<(), ffs::Error> {
    ffs::write(
        build.dir.join(EMBEDS_CSS_FILENAME),
        EMBEDS_CSS
    )?;

    build.reserve_filename(EMBEDS_CSS_FILENAME);

    Ok(())
}

fn generate_site_css(
    build: &mut Build
)-> Result<(), ffs::Error>  {
    let mut css = String::from(SITE_CSS);

    if build.theming_widget {
        css.push_str(THEMING_WIDGET_CSS);
    }

    build.asset_hashes.site_css = Some(url_safe_hash_base64(&css));

    ffs::write(
        build.dir.join(SITE_CSS_FILENAME),
        css
    )?;

    build.reserve_filename(SITE_CSS_FILENAME);

    Ok(())
}

fn generate_theme_css(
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
                include_bytes!("../assets/barlow-v12-latin-regular.woff2")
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

    // TODO: Restore and adapt for new architecture
    // if let Some(background_image) = &theme.background_image {
    //     let target_filename = background_image_target_filename(background_image);

    //     // We are using a pseudo-element floating behind all other page content
    //     // to display the background image. A more straight-forward way would
    //     // be to use "fixed" background positioning on body itself, but Apple
    //     // is seemingly not willing to implement/support this standard in their
    //     // Safari browser, leaving us stuck with this work-around.
    //     // See e.g. https://stackoverflow.com/questions/26372127/background-fixed-no-repeat-not-working-on-mobile
    //     let background_override = formatdoc!("
    //         body::before {{
    //             background: linear-gradient(var(--bg-overlay), var(--bg-overlay)), url({target_filename}) center / cover;
    //             content: '';
    //             display: block;
    //             height: 100vh;
    //             left: 0;
    //             position: fixed;
    //             top: 0;
    //             width: 100vw;
    //             z-index: -1;
    //         }}
    //     ");

    //     css.push_str(&background_override);
    // }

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

    // TODO: Implement dark/light (un-hardcode temporary dark-only)

    let vars_hsl = if let Some(paint) = &theme.dark {
        ProcTheme::print_vars_hsl(paint)
    } else {
        String::new()
    };

    let vars_oklch = if let Some(paint) = &theme.dark {
        ProcTheme::print_vars_oklch(ThemeBase::Dark, paint)
    } else {
        String::new()
    };

    formatdoc!(r#"
        :root {{
            --cover-border-radius: {cover_border_radius};
            --ul-list-style-type: {ul_list_style_type};
        }}
        {vars_hsl}
        @supports (color: oklch(0% 0% 0)) {{
            {vars_oklch}
        }}
    "#)
}
