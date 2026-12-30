# Changes from upstream

fairmixes is a modified version of [Faircamp](https://codeberg.org/simonrepp/faircamp), by
Simon Repp and contributors, licensed AGPL-3.0-or-later. This file is the notice of what was
modified (AGPL-3.0 section 5a). Based on Faircamp **2.0.2** (`728f11c1`). Last updated 2026-12-17.

## Upstream files we modified

| File | Change |
|---|---|
| `renderer/assets/player.js` | Resume playback: saves the position of tracks over 10 minutes in `localStorage` and reopens the player there; the listen button says "Resume" instead of "Listen" when the track would continue from a position; a watchdog reloads a stalled track at its position until the server is back ("Reconnecting…"); listen tracking reports to `/_l` (held back in `localStorage` while offline), including `fail` reports for plays that did not work (`play()` refused, media errors, no start, stalled, given up); a refused `play()` resets the button; when playback ends within 500 ms of starting (some Safari builds do this with Opus) the failing source is dropped and the next one loaded, carrying on from the same position. a pause the visitor did not ask for (a call, the system) is resumed when the page is back, up to three tries in ten minutes (pauses through the player's own toggle are marked and never resumed), from the interrupted position even if the browser reset the audio; Media Session metadata, playback state, position and seek handlers added to upstream's play and pause ones; the playhead redraws 4 times a second and not while hidden; heartbeats report the time spent waiting for data; **behind the `?debug=1` flag:** a trace id, a path probe with a `traceparent` header at every play, and a timeline of the media events sent with each failure |
| `renderer/src/layout.rs`, `renderer/assets/site.css`, `icons/src/lib.rs` | Footer signature: fairmixes' own mark and name linking to this repository, plus a "based on Faircamp" link to faircamp.org (Faircamp's logo is no longer shown). Still switched off by `disable_faircamp_signature` |
| `translations/src/lib.rs`, `renderer/src/scripts/player_script.rs` | Two lines in `lib.rs` plus the new `translations/src/fairmixes.rs`: fork-only strings (the "Resume" and "Reconnecting…" labels and the offline saving texts) with English fallback, kept out of the `Translations` struct so no language file changes. `player_script.rs` hands the strings to the player, `offline_script.rs` to `offline.js` |
| `version/build.rs`, `version/src/lib.rs`, `cli/src/command.rs` | Version banner and generator tags: `FAIRMIXES_REVISION` (set by CI, since the container build has no git) supplies the revision instead of "unknown revision"; the banner reads `fairmixes <revision>, based on Faircamp 2.0.2 (...)` and generator tags `Faircamp 2.0.2 (fairmixes <revision>)` |
| `renderer/src/layout.rs`, `renderer/src/scripts.rs`, `renderer/src/asset_hashes.rs`, `renderer/build.rs` | Offline listening: every page loads `offline.js` and links a web app manifest; the three assets are generated like `player.js` (one script tag and one link in `layout.rs`, a module registered in `scripts.rs`, a hash field in `asset_hashes.rs`, two entries in `build.rs`) |
| `README.md` | **Replaced** with the fork README. Faircamp's README is not copied; it is in git history and at the upstream repository |
| `CHANGELOG.md` | **Replaced** with fairmixes' own changelog. Faircamp's is at https://faircamp.org/changes/ and in git history |
| `CONTRIBUTING.md` | **Replaced** with the fork's contribution guide (Faircamp's feature-request seasons and LLM policy apply to Faircamp, not here) |
| `CODE_OF_CONDUCT.md` | Enforcement contact changed from Faircamp's maintainer to this project's; a note on the change added |
| `.gitattributes` | New file. It marks the three replaced files `merge=ours`, so upstream merges do not overwrite them |
| `.forgejo/` | **Deleted**: Codeberg issue and PR templates, replaced by `.github/` templates |
| `CREDITS.md`, `ALTERNATIVES.md`, `ARCHITECTURE.md`, `BUILD.md` | A fork notice added under the title; the text is Faircamp's, unchanged |
| `docs/index.md`, `docs/topics/01-installation.md` | A fork notice added; the rest is Faircamp's user guide, unchanged |
| `core/src/audio_meta.rs`, `core/src/tag_meta.rs`, `core/src/cache.rs`, `core/src/fair_dir.rs`, `core/src/decode.rs`, `core/src/audio_format_family.rs` | AAC `.m4a` input: accepted, read through ffmpeg, told apart from ALAC by codec |
| `core/src/audio_format.rs`, `core/src/audio/proc_audio.rs`, `core/src/ffmpeg.rs` | AAC output is an MP4 (`.m4a`, `audio/mp4`, faststart, cover art) instead of raw ADTS; ffmpeg runs with `-protocol_whitelist file,pipe` |
| `docs/topics/04-supported-formats.md` | Lists `.m4a` and the unsupported raw `.aac`, marked as fairmixes notes |
| `REUSE.toml` | One annotation covering the files we added |

New files, none of which exist upstream, are `core/src/decode/ffmpeg.rs` and
`core/src/audio_meta/ffmpeg.rs` (reading audio through ffprobe/ffmpeg with a deadline and an output
cap), `translations/src/fairmixes.rs` (fork-only strings), `renderer/assets/offline.js`, `renderer/assets/sw.js` and `renderer/src/scripts/offline_script.rs` (offline listening), everything under `fairmixes/`, plus `CLAUDE.md`,
`.github/`, `.devcontainer/` and `.gitattributes`. Upstream's `REUSE.toml` gained one annotation
covering them. The only upstream files deleted are the Forgejo templates under `.forgejo/`; none was renamed.

## Keeping this file true

Any commit that changes a file Faircamp ships adds it to the table, with the reason. The
upstream-merge canary workflow depends on this list staying short.
