// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::hash::Hash;

use indoc::formatdoc;

use faircamp_core::{
    SiteUrl,
    ProcMultitrack,
    ProcSite,
    ProcTrack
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
    TrackPrefix
};
use crate::paths::page_index_url;
use crate::widgets::SPEED_CONTROLS;
use crate::widgets::volume_controls;

pub fn track_embed_html(
    base_url: &SiteUrl,
    build: &Build,
    multitrack: Option<&ProcMultitrack>,
    site: &ProcSite,
    track: &ProcTrack
) -> String {
    let mut embed_layout = EmbedLayout::new();

    let root_prefix = RootPrefix("../../");
    let track_prefix = TrackPrefix("../");
    let translations = &build.locale.translations;

    let body = if let Some(track_audio) = &track.audio && track_audio.streamable {
        embed_layout.add_player_script();

        let audio_sources = track_audio.assets
            .iter()
            .filter(|audio_asset| audio_asset.stream)
            .map(|audio_asset| {
                let format_dir = &audio_asset.key;
                let format_extension = audio_asset.extension();

                let asset_basename = &track.asset_basename;
                let track_filename = format!("{asset_basename}{format_extension}");

                let track_hash = hash_with_salt(&site.url_salt, |hasher| {
                    track.permalink.hash(hasher);
                    format_dir.hash(hasher);
                    track_filename.hash(hasher);
                });

                let source_type = audio_asset.format.source_type();
                let src = format!("{track_prefix}/{format_dir}/{track_hash}/{track_filename}");

                format!(r#"<source src="{src}" type="{source_type}">"#)
            })
            .collect::<Vec<String>>()
            .join("\n");

        let track_title = &track.title;
        let track_duration_seconds = track_audio.duration;
        let track_title_attribute_escaped = html_escape_inside_attribute(&track_title);
        let track_title_escaped = html_escape_outside_attribute(&track_title);

        let track_rendered = formatdoc!(r#"
            <div class="track" data-duration="{track_duration_seconds}">
                <span class="track_header">
                    <span class="title" title="{track_title_attribute_escaped}">{track_title_escaped}</span>
                </span>
                <audio controls preload="none">
                    {audio_sources}
                </audio>
                <input autocomplete="off" max="{track_duration_seconds}" min="0" step="any" type="range" value="0">
            </div>
        "#);

        let speed_controls = if track.speed_controls { SPEED_CONTROLS } else { "" };
        let r_volume_controls = volume_controls(translations);

        let play_icon = faircamp_icons::play(&translations.play);
        let t_playback_position = &translations.playback_position;

        formatdoc!(r##"
            {track_rendered}
            <div class="player">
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
        "##)
    } else {
        // TODO: Link to the track on the faircamp site. Translate and
        // layout/design this embed variant
        String::from("This track is currently not available for streaming")
    };

    let link_url = page_index_url(base_url, &track.permalink, site);

    embed_layout.render(
        &body,
        build,
        &link_url,
        root_prefix,
        &track.theme,
        &track.title
    )
}
