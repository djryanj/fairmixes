// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;

use indoc::formatdoc;

use faircamp_core::{
    ProcSite,
    ProcMultitrack
};
use faircamp_util::{
    hash_with_salt,
    html_escape_outside_attribute
};

use crate::{
    Build,
    Layout,
    RelatedFeeds,
    MultitrackPrefix,
    RootPrefix
};
use crate::paths::index_suffix;
use crate::widgets::compact_release_identifier;

/// Renders content for pages found under /[release_permalink]/[unlock_permalink]/[hash]/index.html
pub fn multitrack_unlock_html(
    build: &Build,
    multitrack: &ProcMultitrack,
    site: &ProcSite,
    unlock_info: &Option<String>
) -> String {
    let index_suffix = index_suffix(site);
    let multitrack_prefix = MultitrackPrefix("../../");
    let root_prefix = RootPrefix("../../../");

    let translations = &build.locale.translations;

    let mut layout = Layout::new();

    layout.no_indexing();

    let custom_or_default_unlock_info = unlock_info
        .as_ref()
        .map(|text| text.to_string())
        .unwrap_or(translations.default_unlock_info.to_string());

    let t_unlock_permalink = &translations.unlock_permalink;
    let page_hash = hash_with_salt(&site.url_salt, |hasher| {
        multitrack.permalink.hash(hasher);
        t_unlock_permalink.hash(hasher);
    });

    let t_download_code_seems_incorrect = &translations.download_code_seems_incorrect;
    let t_downloads_permalink = &translations.downloads_permalink;
    let t_enter_code_here = &translations.enter_code_here;
    let t_unlock = &translations.unlock;
    let t_unlock_manual_instructions = &translations.unlock_manual_instructions(&page_hash, index_suffix.as_str());
    let content = formatdoc!(r#"
        <div class="unlock_scripted">
            {custom_or_default_unlock_info}

            <br><br>

            <form id="unlock">
                <input class="download_code" placeholder="{t_enter_code_here}" type="text">
                <button name="unlock">{t_unlock}</button>
            </form>
            <script>
                document.querySelector('#unlock').addEventListener('submit', event => {{
                    event.preventDefault();
                    const code = document.querySelector('.download_code').value;
                    const url = `../../{t_downloads_permalink}/${{code}}{index_suffix}`;
                    // TODO: Is this a problem in local-only viewing (file://...)? Test/follow up.
                    fetch(url, {{ method: 'HEAD', mode: 'no-cors' }})
                        .then(response => {{
                            if (response.ok) {{
                                window.location = url;
                            }} else {{
                                alert('{t_download_code_seems_incorrect}');
                            }}
                        }})
                        .catch(error => {{
                            alert('{t_download_code_seems_incorrect}');
                        }});
                }});
            </script>
        </div>
        <div class="unlock_manual">
            {t_unlock_manual_instructions}
        </div>
    "#);

    let multitrack_link = format!("../..{index_suffix}");

    let compact_release_identifier_rendered = compact_release_identifier(
        build,
        index_suffix,
        multitrack,
        &multitrack_link,
        multitrack_prefix,
        root_prefix,
        site
    );

    let t_unlock_downloads = &translations.unlock_downloads;
    let body = formatdoc!(r#"
        <div class="page">
            <div class="page_center">
                <div style="max-width: 28rem;">
                    <h1>{t_unlock_downloads}</h1>
                    {compact_release_identifier_rendered}
                    {content}
                </div>
            </div>
        </div>
    "#);

    let multitrack_title = &multitrack.title;
    let multitrack_title_escaped = html_escape_outside_attribute(multitrack_title);

    layout.add_breadcrumb(format!(r#"<a href="{multitrack_link}">{multitrack_title_escaped}</a>"#));

    let page_title = format!("{t_unlock_downloads} – {multitrack_title}");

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
