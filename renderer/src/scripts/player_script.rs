// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use indoc::formatdoc;

use faircamp_util::ffs;
use faircamp_util::{
    js_escape_inside_single_quoted_string,
    url_safe_hash_base64
};

use crate::Build;

use super::scope_js;

const PLAYER_JS: &str = include_str!(env!("FAIRCAMP_PLAYER_JS"));
const PLAYER_JS_FILENAME: &str = "player.js";

pub fn generate_player_js(
    build: &mut Build
) -> Result<(), ffs::Error> {
    let translations = &build.locale.translations;

    let t_listen = &translations.listen;
    let t_mute = &translations.mute;
    let t_pause = &translations.pause;
    let t_playback_position = &translations.playback_position;
    let t_player_closed = &translations.player_closed;
    let t_player_open_playing_xxx = js_escape_inside_single_quoted_string(&translations.player_open_playing_xxx);
    let t_player_open_with_xxx = js_escape_inside_single_quoted_string(&translations.player_open_with_xxx);
    let t_reconnecting = js_escape_inside_single_quoted_string(faircamp_translations::fairmixes_reconnecting(&build.locale.language_code));
    let t_resume = js_escape_inside_single_quoted_string(faircamp_translations::fairmixes_resume(&build.locale.language_code));
    let t_unmute = &translations.unmute;
    let t_volume = &translations.volume;
    let t_xxx_hours = &translations.xxx_hours;
    let t_xxx_minutes = &translations.xxx_minutes;
    let t_xxx_seconds = &translations.xxx_seconds;

    let mut js = formatdoc!("
        const PLAYER_JS_T = {{
            listen: '{t_listen}',
            mute: '{t_mute}',
            pause: '{t_pause}',
            playbackPosition: '{t_playback_position}',
            playerClosed: '{t_player_closed}',
            playerOpenPlayingXxx: title => '{t_player_open_playing_xxx}'.replace('{{title}}', title),
            reconnecting: '{t_reconnecting}',
            resume: '{t_resume}',
            playerOpenWithXxx: title => '{t_player_open_with_xxx}'.replace('{{title}}', title),
            unmute: '{t_unmute}',
            volume: '{t_volume}',
            xxxHours: hours => '{t_xxx_hours}'.replace('{{xxx}}', hours),
            xxxMinutes: minutes => '{t_xxx_minutes}'.replace('{{xxx}}', minutes),
            xxxSeconds: seconds => '{t_xxx_seconds}'.replace('{{xxx}}', seconds)
        }};
    ");

    js.push_str(PLAYER_JS);

    build.asset_hashes.player_js = Some(url_safe_hash_base64(&js));

    ffs::write(
        build.dir.join(PLAYER_JS_FILENAME),
        scope_js(js)
    )?;

    build.reserve_filename(PLAYER_JS_FILENAME);

    Ok(())
}
