// SPDX-FileCopyrightText: 2022-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;

use indoc::formatdoc;

use faircamp_core::{
    DownloadAccessBundle,
    Locale,
    ProcMultitrack,
    ProcSite,
    ProcTrack
};
use faircamp_util::{
    hash_with_salt,
    html_escape_outside_attribute,
    localized_date_mmmm_d_yyyy
};

use crate::M3U_PLAYLIST_FILENAME;
use crate::{
    Build,
    IndexSuffix,
    Layout,
    OpenGraphMeta,
    RelatedFeeds,
    MultitrackPrefix,
    RootPrefix,
    Truncation
};
use crate::cover_opengraph_image;
use crate::format_duration_hrs_min_sec_adaptive;
use crate::paths::{
    cover_image_160_target_filename,
    index_html_suffix,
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
    list_multitrack_artists,
    list_track_artists,
    multitrack_cover_image,
    unlisted_badge,
    volume_controls,
    waveform
};

/// The actual multitrack release page, featuring the track listing and
/// streaming player, links to downloads, embeds, description, etc.
pub fn multitrack_podcast_html(
    build: &Build,
    multitrack: &ProcMultitrack,
    multitrack_prefix: MultitrackPrefix,
    root_prefix: RootPrefix,
    site: &ProcSite,
) -> String {
    let index_suffix = index_suffix(site);
    let locale = &build.locale;
    let translations = &locale.translations;

    let mut layout = Layout::new();

    layout.add_player_script();

    let download_link = match &multitrack.download_access {
        DownloadAccessBundle::Code { .. } => {
            if multitrack.download_assets_available() {
                let t_unlock_permalink = &translations.unlock_permalink;
                let page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    multitrack.permalink.hash(hasher);
                    t_unlock_permalink.hash(hasher);
                });

                let unlock_icon = faircamp_icons::unlock(&translations.unlock);
                let t_download = &translations.download;

                Some(formatdoc!(r#"
                    <a href="{multitrack_prefix}{t_unlock_permalink}/{page_hash}{index_suffix}">
                        {unlock_icon}
                        <span>{t_download}</span>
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
            if multitrack.download_assets_available() {
                let t_downloads_permalink = &translations.downloads_permalink;
                let page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    multitrack.permalink.hash(hasher);
                    t_downloads_permalink.hash(hasher);
                });

                let download_icon = faircamp_icons::DOWNLOAD;
                let t_download = &translations.download;
                Some(formatdoc!(r#"
                    <a href="{multitrack_prefix}{t_downloads_permalink}/{page_hash}{index_suffix}">
                        {download_icon}
                        <span>{t_download}</span>
                    </a>
                "#))
            } else {
                None
            }
        }
        DownloadAccessBundle::Paycurtain { .. } => {
            if multitrack.download_assets_available() {
                let t_purchase_permalink = &translations.purchase_permalink;
                let page_hash = hash_with_salt(&site.url_salt, |hasher| {
                    multitrack.permalink.hash(hasher);
                    t_purchase_permalink.hash(hasher);
                });

                let buy_icon = faircamp_icons::buy(&translations.buy);
                let t_download = &translations.download;
                Some(formatdoc!(r#"
                    <a href="{multitrack_prefix}{t_purchase_permalink}/{page_hash}{index_suffix}">
                        {buy_icon}
                        <span>{t_download}</span>
                    </a>
                "#))
            } else {
                None
            }
        }
    };

    let longest_track_duration = multitrack.longest_track_duration();

    let more_icon = faircamp_icons::more(Some(&translations.more));

    let show_track_artists = multitrack.varying_track_artists() && site.artist_attribution;

    let r_tracks = multitrack.public_tracks_in_track_order()
        .iter()
        .filter_map(|track| {
            let track_html = render_track(
                build,
                index_suffix,
                locale,
                multitrack,
                multitrack_prefix,
                root_prefix,
                show_track_artists,
                site,
                track
            );

            Some(track_html)
        })
        .collect::<Vec<String>>()
        .join("\n");

    let multitrack_title_escaped = html_escape_outside_attribute(&multitrack.title);

    let mut primary_actions = Vec::new();
    let mut secondary_actions = Vec::new();

    let play_icon = faircamp_icons::play(&translations.play);

    if multitrack.any_streamable_audio() {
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

    // If a more text exists we render the more section
    let mut render_more_section = multitrack.more.is_some();

    let artists;
    let artists_truncated;

    if site.artist_attribution {
        let artist_list = list_multitrack_artists(
            build,
            index_suffix,
            multitrack,
            root_prefix,
            site,
            Truncation::Pass
        );

        let artists_truncation = Truncation::Truncate {
            max_chars: 80,
            others_link_attributes: String::from(r##"href="#more""##)
        };

        let artist_list_truncated = list_multitrack_artists(
            build,
            index_suffix,
            multitrack,
            root_prefix,
            site,
            artists_truncation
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
        let more_label = match &multitrack.more_label {
            Some(label) => label,
            None => *translations.more
        };

        let more_link = formatdoc!(r##"
            <a class="more" href="#more">
                {more_icon} {more_label}
            </a>
        "##);

        primary_actions.push(more_link);

        let r_more = match &multitrack.more {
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
                            <h1>{multitrack_title_escaped}</h1>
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

    if multitrack.copy_link {
        layout.add_clipboard_script();

        let (content_key, content_value) = match &site.base_url {
            Some(base_url) => {
                let multitrack_url = if multitrack.homepage {
                    index_url(base_url, site)
                } else {
                    page_index_url(
                        base_url,
                        &multitrack.permalink,
                        site
                    )
                };

                ("content", multitrack_url)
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

    if site.base_url.is_some() {
        if multitrack.feeds.any_requested() {
            let t_subscribe = &translations.subscribe;
            let t_subscribe_permalink = &translations.subscribe_permalink;
            let feed_icon = faircamp_icons::feed(&translations.feed);

            let subscribe_link = format!(r#"
                <a href="{multitrack_prefix}{t_subscribe_permalink}{index_suffix}">
                    {feed_icon}
                    <span>{t_subscribe}</span>
                </a>
            "#);

            secondary_actions.push(subscribe_link);
        }

        if multitrack.m3u  {
            let t_m3u_playlist = &translations.m3u_playlist;
            let stream_icon = faircamp_icons::STREAM;

            let m3u_playlist_link = formatdoc!(r#"
                <a href="{multitrack_prefix}{M3U_PLAYLIST_FILENAME}">
                    {stream_icon}
                    <span>{t_m3u_playlist}</span>
                </a>
            "#);

            secondary_actions.push(m3u_playlist_link);
        }

        if multitrack.embedding {
            let t_embed = &translations.embed;
            let embed_icon = faircamp_icons::embed(t_embed);

            let embed_link = formatdoc!(r#"
                <a href="{multitrack_prefix}embed_codes{index_suffix}">
                    {embed_icon}
                    <span>{t_embed}</span>
                </a>
            "#);

            secondary_actions.push(embed_link);
        }
    }

    for link in &multitrack.links {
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

    let relative_waveforms = match multitrack.theme.waveforms.relative() {
        true => "",
        false => "data-disable-relative-waveforms "
    };

    let multitrack_title_with_unlisted_badge = if multitrack.unlisted() {
        format!("{multitrack_title_escaped} {}", unlisted_badge(build))
    } else {
        multitrack_title_escaped.clone()
    };

    let cover = multitrack_cover_image(
        multitrack,
        multitrack_prefix,
        translations
    );

    let synopsis = match &multitrack.synopsis {
        Some(synopsis) => {
            let synopsis_escaped = html_escape_outside_attribute(synopsis);
            formatdoc!(r#"<div class="synopsis">{synopsis_escaped}</div>"#)
        }
        None => String::new()
    };

    let tall = if show_track_artists { "tall" } else { "" };

    let speed_controls = if multitrack.any_speed_controls() { SPEED_CONTROLS } else { "" };

    let r_volume_controls = volume_controls(translations);

    let next_track_icon = faircamp_icons::next_track(&translations.next_track);
    let t_playback_position = &translations.playback_position;
    let body = formatdoc!(r##"
        <div class="page">
            <div class="page_split">
                <div class="cover">{cover}</div>
                <div class="abstract">
                    <h1>{multitrack_title_with_unlisted_badge}</h1>
                    {artists_truncated}
                    {r_primary_actions}
                    {synopsis}
                    {r_secondary_actions}
                </div>
            </div>
        </div>
        <div class="page">
            <div class="page_center">
                <div class="podcast tracks" data-longest-duration="{longest_track_duration}" {relative_waveforms}>
                    {r_tracks}
                </div>
            </div>
        </div>
        {r_more}
        <div class="docked_player {tall}">
            <div class="timeline">
                <input aria-label="{t_playback_position}" aria-valuetext="" autocomplete="off" max="" min="0" step="any" type="range" value="0">
                <div class="base"></div>
                <div class="progress" style="width: 0%;"></div>
            </div>
            <div class="elements">
                <button class="playback">
                    {play_icon}
                </button>
                <button class="next_track">
                    {next_track_icon}
                </button>
                {speed_controls}
                {r_volume_controls}
                <span class="track_info">
                    <span class="number"></span>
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

    if multitrack.unlisted() {
        layout.no_indexing();
    }

    if multitrack.platform_integration.enabled() {
        // TODO: Implement content_embeds

        if let Some(base_url) = &site.base_url {
            let multitrack_url = if multitrack.homepage {
                index_url(base_url, site)
            } else {
                page_index_url(
                    base_url,
                    &multitrack.permalink,
                    site
                )
            };

            let mut meta = OpenGraphMeta::new(multitrack.title.clone(), multitrack_url);

            if let Some(synopsis) = &multitrack.synopsis {
                meta.description(synopsis);
            }

            if let Some(cover) = &multitrack.cover {
                let absolute_multitrack_prefix = page_prefix(base_url, &multitrack.permalink);
                let opengraph_image = cover_opengraph_image(cover, &absolute_multitrack_prefix);

                meta.image(opengraph_image);

                if let Some(description) = &cover.description {
                    meta.image_alt(description);
                }
            }

            layout.add_opengraph_meta(meta);
        }
    }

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
        &multitrack.title
    )
}

fn render_track(
    build: &Build,
    index_suffix: IndexSuffix,
    locale: &Locale,
    multitrack: &ProcMultitrack,
    multitrack_prefix: MultitrackPrefix,
    root_prefix: RootPrefix,
    show_track_artists: bool,
    site: &ProcSite,
    track: &ProcTrack
) -> String {
    let translations = &locale.translations;
    let track_permalink = &track.permalink;

    let r_cover_micro = if let Some(track_cover) = &track.cover {
        let target_filename = cover_image_160_target_filename(track_cover);
        format!(r#"<img aria-hidden="true" src="{root_prefix}{track_permalink}/{target_filename}">"#)
    } else if let Some(multitrack_cover) = &multitrack.cover {
        let target_filename = cover_image_160_target_filename(multitrack_cover);
        format!(r#"<img aria-hidden="true" src="{multitrack_prefix}{target_filename}">"#)
    } else {
        // TODO: Implement cover-less tracks/multitracks (= css only cover "frame" or such)
        String::new()
    };

    let cover_or_playback_button;
    let data_duration;
    let streamable_class;
    let time;
    let waveform_and_or_audio;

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
                let src = format!("{root_prefix}{track_permalink}/{format_dir}/{track_hash}/{track_filename_urlencoded}");

                let source_type = audio_asset.format.source_type();
                format!(r#"<source src="{src}" type="{source_type}">"#)
            })
            .collect::<Vec<String>>()
            .join("\n");

        let duration_seconds = track_audio.duration;

        let track_duration_formatted = format_duration_hrs_min_sec_adaptive(
            duration_seconds,
            translations
        );

        let r_waveform = if multitrack.theme.waveforms.enabled() {
            let waveform_svg = waveform(&track_audio.peaks);

            let t_playback_position = &translations.playback_position;
            formatdoc!(r#"
                <div class="waveform">
                    {waveform_svg}
                    <input aria-label="{t_playback_position}" aria-valuetext="" autocomplete="off" max="{duration_seconds}" min="0" step="any" type="range" value="0">
                    <div class="decoration"></div>
                </div>
            "#)
        } else {
            String::new()
        };

        data_duration = format!(r#"data-duration="{duration_seconds}""#);

        time = format!(r#"<span class="time">{track_duration_formatted}</span>"#);

        if track_audio.streamable {
            let play_icon = faircamp_icons::play(&translations.play);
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
        cover_or_playback_button = formatdoc!(r#"
            <span class="track_playback">
                {r_cover_micro}
            </span>
        "#);

        data_duration = String::new();
        streamable_class = "";
        time = String::new();
        waveform_and_or_audio = String::new();
    }

    let track_link_attributes = if let Some(url) = &track.external_page {
        format!(r#"href="{url}" target="_blank""#)
    } else {
        let local_url = if track.homepage {
            let index_html_suffix = index_html_suffix(site);
            format!("{root_prefix}{index_html_suffix}")
        } else {
            format!("{root_prefix}{track_permalink}{index_suffix}")
        };

        format!(r#"href="{local_url}""#)
    };

    let track_artists = if show_track_artists {
        let others_link_attributes = if let Some(url) = &track.external_page {
            format!(r#"href="{url}" target="_blank""#)
        } else {
            let local_url = if track.homepage {
                let index_html_suffix = index_html_suffix(site);
                format!("{root_prefix}{index_html_suffix}")
            } else {
                format!("{root_prefix}{track_permalink}{index_suffix}")
            };

            format!(r#"href="{local_url}#more""#)
        };

        let artists_truncation = Truncation::Truncate {
            max_chars: 80,
            others_link_attributes
        };

        let artists_truncated = list_track_artists(
            build,
            index_suffix,
            root_prefix,
            site,
            artists_truncation,
            track
        );

        format!(r#"<div class="artists">{artists_truncated}</div>"#)
    } else{
        String::new()
    };

    let r_more = if track.more.is_some() {
        let more_label = match &track.more_label {
            Some(label) => label,
            None => *translations.more
        };
        format!(r#"<a href="{root_prefix}{track_permalink}{index_suffix}#more">{more_label}</a>"#)
    } else {
        String::new()
    };

    let track_number = track.number
        .as_ref()
        .and_then(|number| number.display.as_deref())
        .map(|display_number| {
            format!(r#"<span class="number">{display_number}</span>"#)
        })
        .unwrap_or_else(|| String::new());

    let data_speed_controls = if track.speed_controls { "data-speed-controls" } else { "" };

    let title_escaped = html_escape_outside_attribute(&track.title);

    let e_synopsis = match &track.synopsis {
        Some(synopsis) => {
            let synopsis_escaped = html_escape_outside_attribute(synopsis);
            format!("<div>{synopsis_escaped}</div>")
        }
        None => String::new()
    };

    let podcast_extension = formatdoc!(r#"
        <div class="podcast_extension split">{e_synopsis}{r_more}</div>
    "#);

    let released = if let Some(released) = track.released {
        let released_formatted = localized_date_mmmm_d_yyyy(locale.chrono_locale, released);
        released_formatted
    } else {
        String::new()
    };

    formatdoc!(r#"
        <div class="track {streamable_class}" {data_duration} {data_speed_controls}>
            <div class="split">
                {cover_or_playback_button}
                <div>
                    <h2>
                        {track_number}
                        <a class="title" {track_link_attributes}>{title_escaped}</a>
                    </h2>
                    {track_artists}
                    <div class="details">
                        {released} {time}
                    </div>
                </div>
            </div>
            <div>
                {waveform_and_or_audio}
            </div>
            {podcast_extension}
        </div>
    "#)
}
