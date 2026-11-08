// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;

use indoc::formatdoc;

use faircamp_core::{
    DownloadAccessBundle,
    ProcMultitrack,
    ProcSite,
    ProcTrack,
    SiteUrl
};
use faircamp_util::{
    hash_with_salt,
    html_escape_outside_attribute
};

use crate::{
    Build,
    Layout,
    MultitrackPrefix,
    OpenGraphMeta,
    Prefix,
    RelatedFeeds,
    RootPrefix,
    TrackPrefix,
    Truncation
};
use crate::cover_opengraph_image;
use crate::format_duration_mss_hmmss_adaptive;
use crate::paths::{
    cover_image_160_target_filename,
    index_suffix,
    index_url,
    page_index_url,
    page_prefix
};
use crate::widgets::SPEED_CONTROLS;
use crate::widgets::{
    copy_button,
    external_downloads,
    link_action,
    list_track_artists,
    multitrack_cover_image,
    track_cover_image,
    unlisted_badge,
    volume_controls,
    waveform
};

pub fn track_html(
    build: &Build,
    multitrack: Option<&ProcMultitrack>,
    root_prefix: RootPrefix,
    site: &ProcSite,
    track: &ProcTrack,
    track_prefix: TrackPrefix
) -> String {
    let index_suffix = index_suffix(site);
    let translations = &build.locale.translations;

    let mut layout = Layout::new();

    layout.add_player_script();

    let download_link = match &track.download_access {
        DownloadAccessBundle::Code { .. } => {
            if track.download_assets_available() {
                let t_unlock_permalink = &translations.unlock_permalink;
                let page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    track.permalink.hash(hasher);
                    t_unlock_permalink.hash(hasher);
                });

                let unlock_icon = faircamp_icons::unlock(&translations.unlock);
                let t_downloads = &translations.downloads;

                Some(formatdoc!(r#"
                    <a href="{track_prefix}{t_unlock_permalink}/{page_hash}{index_suffix}">
                        {unlock_icon}
                        <span>{t_downloads}</span>
                    </a>
                "#))
            } else {
                None
            }
        }
        DownloadAccessBundle::Disabled => None,
        DownloadAccessBundle::External { download_links } => {
            let (button, modal) = external_downloads(download_links, translations);

            layout.add_trailing_content(modal);

            Some(button)
        }
        DownloadAccessBundle::Free => {
            if track.download_assets_available() {
                let t_downloads_permalink = &translations.downloads_permalink;
                let page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    track.permalink.hash(hasher);
                    t_downloads_permalink.hash(hasher);
                });

                let download_icon = faircamp_icons::DOWNLOAD;
                let t_downloads = &translations.downloads;

                Some(formatdoc!(r#"
                    <a href="{track_prefix}{t_downloads_permalink}/{page_hash}{index_suffix}">
                        {download_icon}
                        <span>{t_downloads}</span>
                    </a>
                "#))
            } else {
                None
            }
        }
        DownloadAccessBundle::Paycurtain { .. } => {
            if track.download_assets_available() {
                let t_purchase_permalink = &translations.purchase_permalink;
                let page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    track.permalink.hash(hasher);
                    t_purchase_permalink.hash(hasher);
                });

                let buy_icon = faircamp_icons::buy(&translations.buy);
                let t_downloads = &translations.downloads;
                Some(formatdoc!(r#"
                    <a href="{track_prefix}{t_purchase_permalink}/{page_hash}{index_suffix}">
                        {buy_icon}
                        <span>{t_downloads}</span>
                    </a>
                "#))
            } else {
                None
            }
        }
    };

    let track_title = &track.title;
    let track_title_escaped = html_escape_outside_attribute(&track_title);

    let compact;
    let t_playback_position = &translations.playback_position;

    let r_cover_micro = if let Some(track_cover) = &track.cover {
        let target_filename = cover_image_160_target_filename(track_cover);
        format!(r#"<img aria-hidden="true" src="{track_prefix}{target_filename}">"#)
    } else if let Some(multitrack) = multitrack {
        if let Some(multitrack_cover) = &multitrack.cover {
            let multitrack_permalink = &multitrack.permalink;
            let target_filename = cover_image_160_target_filename(multitrack_cover);
            format!(r#"<img aria-hidden="true" src="{root_prefix}{multitrack_permalink}/{target_filename}">"#)
        } else {
            String::new()
        }
    } else {
        // TODO: Implement cover-less tracks/multitracks (= css only cover "frame" or such)
        String::new()
    };

    let cover_or_playback_button;
    let data_duration;
    let data_longest_duration;
    let streamable_class;
    let time;
    let waveform_and_or_audio;

    let play_icon = faircamp_icons::play(&translations.play);

    if let Some(track_audio) = &track.audio {
        let audio_sources = track_audio.assets
            .iter()
            .filter(|audio_asset| audio_asset.stream)
            .map(|audio_asset| {
                let format_dir = &audio_asset.key;
                let format_extension = audio_asset.extension();

                let asset_basename = &track.asset_basename;
                let track_filename = format!("{asset_basename}.{format_extension}");

                let track_hash = hash_with_salt(&site.url_salt, |hasher| {
                    track.permalink.hash(hasher);
                    format_dir.hash(hasher);
                    track_filename.hash(hasher);
                });

                let track_filename_urlencoded = urlencoding::encode(&track_filename);
                let src = format!("{track_prefix}{format_dir}/{track_hash}/{track_filename_urlencoded}");

                let source_type = audio_asset.format.source_type();
                 format!(r#"<source src="{src}" type="{source_type}">"#)
            })
            .collect::<Vec<String>>()
            .join("\n");

        let duration_seconds = track_audio.duration;
        let track_duration_formatted = format_duration_mss_hmmss_adaptive(duration_seconds);

        let r_waveform = if track.theme.waveforms.enabled() {
            compact = "";
            let waveform_svg = waveform(&track_audio.peaks);

            formatdoc!(r#"
                <div class="waveform">
                    {waveform_svg}
                    <input aria-label="{t_playback_position}" aria-valuetext="" autocomplete="off" max="{duration_seconds}" min="0" step="any" type="range" value="0">
                    <div class="decoration"></div>
                </div>
            "#)
        } else {
            compact = "compact";
            String::new()
        };


        data_duration = format!(r#"data-duration="{duration_seconds}""#);
        data_longest_duration = format!(r#"data-longest-duration="{duration_seconds}""#);

        time = format!(r#"<span class="time">{track_duration_formatted}</span>"#);

        if track_audio.streamable {
            cover_or_playback_button = formatdoc!(r#"
                <button class="track_playback" tabindex="-1">
                    <span class="icon">
                        {play_icon}
                    </span>
                    {r_cover_micro}
                </button>
            "#);

            streamable_class = "streamable";

            waveform_and_or_audio = formatdoc!(r#"
                {r_waveform}
                <audio controls preload="none">
                    {audio_sources}
                </audio>
            "#);
        } else {
            cover_or_playback_button = formatdoc!(r#"
                <span class="track_playback">
                    {r_cover_micro}
                </span>
            "#);

            streamable_class = "";
            waveform_and_or_audio = r_waveform;
        }
    } else {
        compact = "";

        cover_or_playback_button = formatdoc!(r#"
            <span class="track_playback">
                {r_cover_micro}
            </span>
        "#);

        data_duration = String::new();
        data_longest_duration = String::new();
        streamable_class = "";
        time = String::new();
        waveform_and_or_audio = String::new();
    }

    let data_speed_controls = if track.speed_controls { "data-speed-controls" } else { "" };

    let r_track = formatdoc!(r#"
        <div class="track {streamable_class}" {data_duration} {data_speed_controls}>
            {cover_or_playback_button}
            <div>
                <div>
                    <span class="title">{track_title_escaped}</span>
                </div>
                {waveform_and_or_audio}
            </div>
            </span>
            <div>
                {time}
            </div>
        </div>
    "#);

    let mut primary_actions = Vec::new();

    if track.streamable() {
        let t_listen = &translations.listen;
        let listen_button = formatdoc!(r#"
            <button class="emphasized listen">
                <span class="icon">{play_icon}</span>
                <span class="label">{t_listen}</span>
            </button>
        "#);

        primary_actions.push(listen_button);
    }

    if let Some(download_link) = download_link {
        primary_actions.push(download_link);
    }

    // If a more text exists we render the more section (if not we apply
    // further criteria afterwards)
    let mut render_more_section = track.more.is_some();

    let artists;
    let artists_truncated;

    if site.artist_attribution {
        let artist_list = list_track_artists(
            build,
            index_suffix,
            root_prefix,
            site,
            Truncation::Pass,
            track
        );

        let artists_truncation = Truncation::Truncate {
            max_chars: 80,
            others_link_attributes: String::from(r##"href="#more""##)
        };

        let artist_list_truncated = list_track_artists(
            build,
            index_suffix,
            root_prefix,
            site,
            artists_truncation,
            track
        );

        // If the artists were truncated in the header area, we need to render
        // them in full in the more section, which we then need to render in
        // general.
        render_more_section = render_more_section || artist_list_truncated.truncated;

        artists = format!(r#"<div class="release_artists">{artist_list}</div>"#);
        artists_truncated = format!(r#"<div class="release_artists">{artist_list_truncated}</div>"#);
    } else {
        artists = String::new();
        artists_truncated = String::new();
    };

    let r_more = if render_more_section  {
        let more_label = match &track.more_label {
            Some(label) => label,
            None => *translations.more
        };

        let more_icon = faircamp_icons::more(Some(&translations.more));
        let more_link = formatdoc!(r##"
            <a class="more" href="#more">
                {more_icon} {more_label}
            </a>
        "##);

        primary_actions.push(more_link);

        let r_more = match &track.more {
            Some(html_and_stripped) => format!(
                r#"<div class="text">{}</div>"#,
                html_and_stripped.html
            ),
            None => String::new()
        };
        formatdoc!(r#"
            <a class="scroll_target" id="more"></a>
            <div class="page">
                <div class="page_center">
                    <div class="page_more">
                        <div class="release_info">
                            <h1>{track_title_escaped}</h1>
                            {artists}
                        </div>
                        {r_more}
                    </div>
                </div>
            </div>
        "#)
    } else {
        String::new()
    };

    let r_primary_actions = if primary_actions.is_empty() {
        String::new()
    } else {
        let joined = primary_actions.join("");

        formatdoc!(r#"
            <div class="actions primary">
                {joined}
            </div>
        "#)
    };

    let mut secondary_actions = Vec::new();

    if track.copy_link {
        layout.add_clipboard_script();

        let (content_key, content_value) = match &site.base_url {
            Some(base_url) => {
                let track_url = if track.homepage {
                    index_url(base_url, site)
                } else {
                    page_index_url(
                        base_url,
                        &track.permalink,
                        site
                    )
                };

                ("content", track_url)
            }
            None => ("dynamic-url", String::new())
        };

        let r_copy_link = copy_button(
            content_key,
            &content_value,
            &translations.copy_link
        );

        secondary_actions.push(r_copy_link);
    }

    if track.embedding && track.streamable() && site.base_url.is_some() {
        let embed_icon = faircamp_icons::embed(&translations.embed);
        let t_embed = &translations.embed;

        // TODO: /embed/ uses no embed_permalink translation? Should(n't) it?
        //       Later note: A reason against translation might be url stability.
        //       The embed url is supposed to be as long-term stable as possible,
        //       but interpolating a translation makes the url instable in case
        //       of (intended or accidental) translation changes and changes of the
        //       the locale of the faircamp page in general.
        // TODO: But the above note does not actually apply to /embed_codes/ (!)
        //       (the page where you get the embed codes, not the embed itself)
        //        so that permalink can definitely be translated?
        let embed_link = formatdoc!(r#"
            <a href="{track_prefix}embed_codes{index_suffix}">
                {embed_icon}
                <span>{t_embed}</span>
            </a>
        "#);

        secondary_actions.push(embed_link);
    }

    for link in &track.links {
        let r_link = link_action(link, translations);
        secondary_actions.push(r_link);
    }

    let r_secondary_actions = if secondary_actions.is_empty() {
        String::new()
    } else {
        let joined = secondary_actions.join("");

        formatdoc!(r#"
            <div class="actions">
                {joined}
            </div>
        "#)
    };

    let relative_waveforms = match track.theme.waveforms.relative() {
        true => "",
        false => "data-disable-relative-waveforms"
    };

    let track_title_with_unlisted_badge = if track.unlisted() {
        format!("{track_title_escaped} {}", unlisted_badge(build))
    } else {
        track_title_escaped.clone()
    };

    let cover = if let Some(cover_image) = &track.cover {
        track_cover_image(
            cover_image,
            track_prefix,
            translations
        )
    } else if let Some(multitrack) = multitrack {
        let multitrack_permalink = &multitrack.permalink;
        let multitrack_prefix = format!("{root_prefix}{multitrack_permalink}/");

        multitrack_cover_image(
            multitrack,
            MultitrackPrefix::new(&multitrack_prefix),
            translations
        )
    } else {
        // TODO: Follow up eventually if/how we implement completely
        // cover-less stuff (when even procedural covers are disabled)
        String::new()
    };

    let synopsis = match &track.synopsis {
        Some(synopsis) => {
            let synopsis_escaped = html_escape_outside_attribute(synopsis);
            formatdoc!(r#"<div class="synopsis">{synopsis_escaped}</div>"#)
        }
        None => String::new()
    };

    let track_number = track.number
        .as_ref()
        .and_then(|number| number.display.as_deref())
        .map(|display_number| {
            format!(r#"<span class="number">{display_number}</span>"#)
        })
        .unwrap_or_else(|| String::new());

    let speed_controls = if track.speed_controls { SPEED_CONTROLS } else { "" };
    let r_volume_controls = volume_controls(translations);

    let body = formatdoc!(r##"
        <div class="page">
            <div class="page_split">
                <div class="cover">{cover}</div>
                <div class="abstract">
                    <h1>
                        {track_number}
                        {track_title_with_unlisted_badge}
                    </h1>
                    {artists_truncated}
                    {r_primary_actions}
                    {synopsis}
                    {r_secondary_actions}
                </div>
            </div>
        </div>
        <div class="page">
            <div class="page_center">
                <div class="album {compact} tracks" {data_longest_duration} {relative_waveforms}>
                    {r_track}
                </div>
            </div>
        </div>
        {r_more}
        <div class="docked_player">
            <div class="timeline">
                <input aria-label="{t_playback_position}" aria-valuetext="" autocomplete="off" max="" min="0" step="any" type="range" value="0">
                <div class="base"></div>
                <div class="progress" style="width: 0%;"></div>
            </div>
            <div class="elements">
                <button class="playback">
                    {play_icon}
                </button>
                {speed_controls}
                {r_volume_controls}
                <span class="track_info">
                    <span class="title_wrapper"></span>
                </span>
                <span class="time">
                    <span class="current"></span>
                    <span>/</span>
                    <span class="total"></span>
                </span>
            </div>
        </div>
        <div aria-label="" class="docked_player_status" role="status"></div>
    "##);

    if let Some(multitrack) = multitrack {
        let multitrack_permalink = &multitrack.permalink;
        let multitrack_title_escaped = html_escape_outside_attribute(&multitrack.title);
        layout.add_breadcrumb(format!(r#"<a href="{root_prefix}{multitrack_permalink}{index_suffix}">{multitrack_title_escaped}</a>"#));
    }

    if track.unlisted() {
        layout.no_indexing();
    }

    if track.platform_integration.enabled() {
        // TODO: Implement content_embeds

        if let Some(base_url) = &site.base_url {
            let meta = track_opengraph_metadata(
                base_url,
                multitrack,
                site,
                track
            );

            layout.add_opengraph_meta(meta);
        }
    }

    let render = |related_feeds| {
        layout.render(
            &body,
            build,
            related_feeds,
            root_prefix,
            site,
            &track.theme,
            &track_title
        )
    };

    if let Some(multitrack) = multitrack {
        let multitrack_permalink = &multitrack.permalink;
        let multitrack_prefix = format!("{root_prefix}{multitrack_permalink}/");
        let related_feeds = RelatedFeeds::available(
            &multitrack.feeds,
            Prefix::new(&multitrack_prefix)
        );

        render(related_feeds)
    } else {
        render(RelatedFeeds::NotAvailable)
    }
}

pub fn track_opengraph_metadata(
    base_url: &SiteUrl,
    multitrack: Option<&ProcMultitrack>,
    site: &ProcSite,
    track: &ProcTrack
) -> OpenGraphMeta {
    let track_url = if track.homepage {
        index_url(base_url, site)
    } else {
        page_index_url(
            base_url,
            &track.permalink,
            site
        )
    };

    let mut meta = OpenGraphMeta::new(track.title.clone(), track_url);

    if let Some(synopsis) = &track.synopsis {
        meta.description(synopsis);
    }

    if let Some(cover_image) = &track.cover {
        let absolute_track_prefix = page_prefix(base_url, &track.permalink);
        let opengraph_image = cover_opengraph_image(cover_image, &absolute_track_prefix);

        meta.image(opengraph_image);

        if let Some(description) = &cover_image.description {
            meta.image_alt(description);
        }
    } else if let Some(multitrack) = multitrack {
        if let Some(cover_image) = &multitrack.cover {
            let absolute_multitrack_prefix = page_prefix(base_url, &multitrack.permalink);
            let opengraph_image = cover_opengraph_image(cover_image, &absolute_multitrack_prefix);

            meta.image(opengraph_image);

            if let Some(description) = &cover_image.description {
                meta.image_alt(description);
            }
        }
    }

    meta
}
