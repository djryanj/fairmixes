// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;
use std::ops::Range;

use indoc::formatdoc;

use faircamp_core::{
    Price,
    ProcArchive,
    ProcMultitrack,
    ProcSite,
    SortDirection
};
use faircamp_util::{hash_with_salt, html_escape_outside_attribute};

use crate::{
    Build,
    Layout,
    RelatedFeeds,
    MultitrackPrefix,
    RootPrefix
};
use crate::paths::index_suffix;
use crate::widgets::compact_release_identifier;

/// Renders content for pages found under /[release_permalink]/[purchase_permalink]/[hash]/index.html
pub fn multitrack_purchase_html(
    build: &Build,
    multitrack: &ProcMultitrack,
    payment_info: Option<&str>,
    price: &Price,
    site: &ProcSite
) -> String {
    let index_suffix = index_suffix(site);
    let multitrack_prefix = MultitrackPrefix::new("../../");
    let root_prefix = RootPrefix::new("../../../");

    let translations = &build.locale.translations;

    let mut layout = Layout::new();

    layout.no_indexing();

    let currency_code = &price.currency_code;
    let currency_symbol = &price.currency_symbol;

    let price_display = |text: &str| {
        formatdoc!(r#"
            <div style="align-items: center; column-gap: .5rem; display: flex; position: relative;">
                {currency_symbol} {text} {currency_code}
            </div>
            <br>
        "#)
    };

    let price_input = |range: &Range<f32>, placeholder: &str| {
        let data_max = if range.end == f32::INFINITY {
            String::new()
        } else {
            format!(r#"data-max="{}""#, range.end)
        };
        let min = range.start;

        let t_name_your_price = &translations.name_your_price;
        formatdoc!(r#"
            <label for="price">{t_name_your_price}</label><br><br>
            <div style="align-items: center; column-gap: .5rem; display: flex; position: relative;">
                <span style="position: absolute; left: .5rem;">{currency_symbol}</span>
                <input autocomplete="off"
                       {data_max}
                       data-min="{min}"
                       id="price"
                       pattern="[0-9]+([.,][0-9]+)?"
                       placeholder="{placeholder}"
                       style="padding-left: 1.5rem; width: 8rem;"
                       type="text">
                {currency_code}
            </div>
            <br>
        "#)
    };

    let r_price_display;
    let r_price_input;
    if price.range.end == f32::INFINITY {
        let placeholder = translations.xxx_or_more(&price.range.start.to_string());
        r_price_display = price_display(&placeholder);
        r_price_input = price_input(&price.range, &placeholder);
    } else if price.range.start == price.range.end {
        let t_price = &translations.price;
        let price = &price.range.start;
        let text = format!("{t_price} {currency_symbol}{price} {currency_code}");
        r_price_display = price_display(&text);
        r_price_input = text;
    } else if price.range.start > 0.0 {
        let placeholder = format!("{}-{}", price.range.start, price.range.end);
        r_price_display = price_display(&placeholder);
        r_price_input = price_input(&price.range, &placeholder);
    } else {
        let placeholder = translations.up_to_xxx(&price.range.end.to_string());
        r_price_display = price_display(&placeholder);
        r_price_input = price_input(&price.range, &placeholder);
    }

    let t_downloads_permalink = &translations.downloads_permalink;
    let download_page_hash = hash_with_salt(&site.url_salt, |hasher| {
        multitrack.permalink.hash(hasher);
        t_downloads_permalink.hash(hasher);
    });

    let mut multitrack_archives_sorted: Vec<&ProcArchive> = multitrack.archives.iter().collect();

    multitrack_archives_sorted.sort_by(|a, b|
        ProcArchive::cmp_download_rank(a, b, SortDirection::Asc)
    );

    let r_formats = multitrack_archives_sorted
        .iter()
        .map(|archive| {
            archive.formats
                .iter()
                .map(|format| format.user_label())
                .collect::<Vec<String>>()
                .join("/")
        })
        .collect::<Vec<String>>()
        .join(", ");

    let payment_info = payment_info.unwrap_or(&translations.default_payment_info);

    let t_available_formats = &translations.available_formats;
    let t_confirm = &translations.confirm;
    let t_continue = &translations.r#continue;
    let t_made_or_arranged_payment = &translations.made_or_arranged_payment;
    let content = formatdoc!(r#"
        <div id="confirm_price">
            <div class="interactive">
                <form action="{multitrack_prefix}{t_downloads_permalink}/{download_page_hash}{index_suffix}">
                    {r_price_input}
                    <button>{t_confirm}</button>
                </form>
            </div>
            <div class="non_interactive">
                {r_price_display}
            </div>
            <div style="font-size: .9rem; margin: 1rem 0;">
                {t_available_formats} {r_formats}
            </div>
        </div>
        <div class="payment">
            <div class="text">
                {payment_info}
            </div>

            <form action="{multitrack_prefix}{t_downloads_permalink}/{download_page_hash}{index_suffix}">
                <input autocomplete="off" id="confirm_payment" required type="checkbox">
                <label for="confirm_payment">{t_made_or_arranged_payment}</label>
                <br><br>
                <button id="continue">
                    {t_continue}
                </button>
            </form>
        </div>
        <script>
            document.querySelector('#continue').classList.add('disabled');
            document.querySelector('#continue').addEventListener('click', () => {{
                if (!document.querySelector('#confirm_payment').checked) {{ event.preventDefault() }}
            }});

            document.querySelector('#confirm_price form').addEventListener('submit', event => {{
                event.preventDefault();

                const priceField = event.target.price;
                if (priceField) {{
                    const max = priceField.dataset.max ? parseFloat(priceField.dataset.max) : null;
                    const min = priceField.dataset.min ? parseFloat(priceField.dataset.min) : null;
                    const price = parseFloat(priceField.value.replace(',', '.'));

                    if (isNaN(price)) {{
                        // TODO: Localize (or preferably find way to avoid text)
                        // TODO: Render in interface itself (no alert)
                        alert('Please enter a price');
                        return;
                    }}

                    if (min !== null && price < min) {{
                        // TODO: Localize (or preferably find way to avoid text)
                        // TODO: Render in interface itself (no alert)
                        alert(`Minimum price is ${{min}}`);
                        return;
                    }}

                    if (max !== null && price > max) {{
                        // TODO: Localize (or preferably find way to avoid text)
                        // TODO: Render in interface itself (no alert)
                        alert(`Maximum price is ${{max}}`);
                        return;
                    }}

                    if (price === 0) {{
                        location.href = event.target.action;
                        return;
                    }}
                }}

                document.querySelector('#confirm_price').style.display = 'none';
                document.querySelector('.payment').classList.add('active');
            }});

            document.querySelector('#confirm_payment').addEventListener('change', () => {{
                document.querySelector('#continue').classList.toggle('disabled', !document.querySelector('#confirm_payment').checked)
            }});
        </script>
    "#);

    let multitrack_link = if multitrack.homepage {
        format!("../../..{index_suffix}")
    } else {
        format!("../..{index_suffix}")
    };

    let compact_multitrack_identifier_rendered = compact_release_identifier(
        build,
        index_suffix,
        multitrack,
        &multitrack_link,
        multitrack_prefix,
        root_prefix,
        site
    );

    let t_purchase_downloads = &translations.purchase_downloads;
    let body = formatdoc!(r#"
        <div class="page">
            <div class="page_center">
                <div style="max-width: 28rem;">
                    <h1>{t_purchase_downloads}</h1>
                    {compact_multitrack_identifier_rendered}
                    {content}
                </div>
            </div>
        </div>
    "#);

    let multitrack_title = &multitrack.title;
    let multitrack_title_escaped = html_escape_outside_attribute(multitrack_title);

    layout.add_breadcrumb(format!(r#"<a href="{multitrack_link}">{multitrack_title_escaped}</a>"#));

    let page_title = format!("{t_purchase_downloads} – {multitrack_title}");

    let related_feeds = RelatedFeeds::available(
        &multitrack.feeds,
        multitrack_prefix.into_prefix()
    );

    layout.render(
        &body,
        build,
        related_feeds,
        root_prefix,
        site,
        &multitrack.theme,
        &page_title
    )
}
