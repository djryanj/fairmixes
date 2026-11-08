// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;

use indoc::formatdoc;

use faircamp_core::{
    ProcMultitrack,
    ProcSite,
    SiteUrl
};
use faircamp_util::{
    hash_with_salt,
    html_escape_inside_attribute,
    html_escape_outside_attribute
};

use crate::{
    Build,
    EmbedLayout,
    RootPrefix,
    Truncation
};
use crate::paths::{
    index_html_suffix,
    index_suffix,
    page_index_url
};
use crate::widgets::SPEED_CONTROLS;
use crate::widgets::{list_track_artists, volume_controls};

pub fn multitrack_embed_html(
    base_url: &SiteUrl,
    build: &Build,
    multitrack: &ProcMultitrack,
    site: &ProcSite
) -> String {
    let mut embed_layout = EmbedLayout::new();

    let index_suffix = index_suffix(site);
    let root_prefix = RootPrefix::new("../../");
    let translations = &build.locale.translations;

    let varying_track_artists = multitrack.varying_track_artists();

    let body = if multitrack.any_streamable_audio() {
        embed_layout.add_player_script();

        let tracks_rendered = multitrack.tracks
            .iter()
            .filter_map(|track| {
                if let Some(track_audio) = &track.audio {
                    if !track_audio.streamable {
                        return None;
                    }

                    let track_permalink = &track.permalink;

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

                    let track_duration_seconds = track_audio.duration;

                    let track_number = track.number
                        .as_ref()
                        .and_then(|number| number.display.as_deref())
                        .map(|display_number| {
                            format!(r#"<span class="number">{display_number}</span>"#)
                        })
                        .unwrap_or_else(|| String::new());

                    let track_url = if let Some(url) = &track.external_page {
                        url.clone()
                    } else {
                        if track.homepage {
                            let index_html_suffix = index_html_suffix(site);
                            format!("{root_prefix}{index_html_suffix}")
                        } else {
                            format!("{root_prefix}{track_permalink}{index_suffix}")
                        }
                    };

                    let track_artists = if varying_track_artists {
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

                        format!(r#"&nbsp;&nbsp;/&nbsp;&nbsp;<span class="artists">{artists_truncated}</span>"#)
                    } else {
                        String::new()
                    };

                    let data_speed_controls = if track.speed_controls { "data-speed-controls" } else { "" };

                    let title_escaped = html_escape_outside_attribute(&track.title);
                    let title_attribute_escaped = html_escape_inside_attribute(&track.title);

                    Some(formatdoc!(r#"
                        <div class="track" data-duration="{track_duration_seconds}" {data_speed_controls}>
                            <div class="track_header">
                                {track_number}
                                <span>
                                    <a class="title" href="{track_url}" target="_parent" title="{title_attribute_escaped}">{title_escaped}</a>{track_artists}
                                </span>
                            </div>
                            <audio controls preload="none">
                                {audio_sources}
                            </audio>
                            <input autocomplete="off" max="{track_duration_seconds}" min="0" step="any" type="range" value="0">
                        </div>
                    "#))
                } else {
                    None
                }
            })
            .collect::<Vec<String>>()
            .join("\n");

        let tall = if multitrack.varying_track_artists() { "tall" } else { "" };

        let r_volume_controls = volume_controls(translations);

        let next_track_icon = faircamp_icons::next_track(&translations.next_track);
        let play_icon = faircamp_icons::play(&translations.play);
        let previous_track_icon = faircamp_icons::previous_track(&translations.previous_track);
        let t_playback_position = &translations.playback_position;

        let speed_controls = if multitrack.any_speed_controls() { SPEED_CONTROLS } else { "" };

        formatdoc!(r##"
            {tracks_rendered}
            <div class="player {tall}">
                <div class="timeline">
                    <input aria-label="{t_playback_position}" aria-valuetext="" autocomplete="off" max="" min="0" step="any" type="range" value="0">
                    <div class="base"></div>
                    <div class="progress" style="width: 0%;"></div>
                </div>
                <div class="elements">
                    <button class="previous_track" disabled>
                        {previous_track_icon}
                    </button>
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
        "##)
    } else {
        // TODO: Link to the release on the faircamp site. Translate and
        // layout/design this embed variant
        String::from("This release is currently not available for streaming")
    };

    let link_url = page_index_url(
        base_url,
        &multitrack.permalink,
        site
    );

    embed_layout.render(
        &body,
        build,
        &link_url,
        root_prefix,
        &multitrack.theme,
        &multitrack.title
    )
}
