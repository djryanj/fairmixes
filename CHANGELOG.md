<!--
    SPDX-FileCopyrightText: 2026 fairmixes contributors
    SPDX-License-Identifier: CC0-1.0
-->

# Changelog

What changed in **fairmixes**, a fork of [Faircamp](https://codeberg.org/simonrepp/faircamp) by
Simon Repp and contributors. This file lists only what this fork changed. It starts from
Faircamp **2.0.2**; Faircamp's own release notes, for that version and every one before and after
it, are at <https://faircamp.org/changes/>, and its history is in this repository's git log.

There are no tagged releases yet.

## Unreleased

### Added

- Resuming after an interruption: a pause the visitor did not ask for (a phone call, the system) is noted, and the
  track plays on when the page is in front of the visitor again, or Safari reports the audio session active, up to
  three tries within ten minutes. A pause from the player's own button, the keyboard or the lock screen is never
  resumed. Reported as `info` events (`interrupted:<visibility>`, `resume:<trigger>`, `resumed`).
- Media Session: the lock screen and notification show the title, artist and cover, and offer skip back (10 s),
  skip forward (30 s) and seeking, with the playback state and position kept current.
- Every heartbeat says how many times, and for how long, the audio waited for data (`w`, `wm`), and the watchdog's
  reloads are reported (`info` `watchdog:` and `reconnect:error`).
- The debug detail (trace id, path probe, event timeline) is now a per-device flag: open any page with `?debug=1`
  (`?debug=0` clears it). Off by default, except in debug images (builder tags containing `-debug`), where it is always on. nginx logs one `{"dbg"` line per audio request and probe.
- Debug tracing (behind the flag above): a trace id per page load, a path probe with a W3C `traceparent` at every
  play, a timeline of the audio element's events sent with each failure, and a `gave-up` failure. See
  `fairmixes/docs/DEBUG-TRACE.md`.
- Failed plays are reported (a `fail` listen event with the reason and the audio element's state, including
  `stalled` for audio that says it plays but does not move), to
  find the intermittent "loading icon never goes away" on some phones.
- Offline saving looks like the streaming apps': a "Save offline" button beside Listen and Downloads
  (an arrow, a ring that fills while saving, a check once saved), and tapping "Saved" opens a small sheet to
  remove or update the saved copy. The saved mixes listed on the home page have a Remove button each.
- Offline listening: a mix page offers "Save for offline listening" (not "download": the site
  already has a Downloads page for files), which keeps the audio
  (the file the browser would play) in the browser's own storage. Pages and the downloaded audio then
  open, play, seek and resume with no network at all, tested with the whole browser offline and after
  closing and reopening it. A cut-off download keeps what it has and continues where it stopped; a mix
  replaced on the server is flagged "newer version online" (the old copy keeps working until updated);
  storage the browser cleared is noticed; a mix that was not downloaded says it is not available
  offline. The site also has a web app manifest, so it can be added to a home screen. Listens made
  offline are reported, with their age, when the network is back. See `fairmixes/docs/FEATURES.md`.
- Listen tracking: the player reports `play`, a heartbeat every 30 s, and `stop` to `/_l` on the
  same site; the web image answers 204 and logs one JSON line per valid event (rate-limited per
  client). No backend, cookie or stored identifier; the session id lives in memory. See
  `fairmixes/docs/LISTEN-TRACKING.md`, which also has tested queries for listens and for who is
  listening now.
- Reconnecting player: if the server goes away (a pod restart, a dropped connection) for longer
  than the audio already buffered lasts, the player used to die silently on an iPhone-shaped
  WebKit and stay dead after the server returned. It now reloads the audio at the position it
  stopped at, with growing pauses, says "Reconnecting…" on the listen button, and stops if the
  visitor presses it. Measured with a restarting scratch pod before it was built.
- Resume playback: a track over 10 minutes remembers where you stopped (in the browser's
  `localStorage`) and the player reopens there, paused, when you come back or reload. An explicit
  `#t=` in the address wins; short mixes are never saved; the entry is dropped at the very start,
  in the last 10 seconds, and when the mix's duration no longer matches.
- `fairmixes-builder` and `fairmixes-web` container images, built by CI, based on Alpine and
  pinned by digest. The builder needs no network and writes to one folder; the web image holds no
  build tools. Both carry labels crediting Faircamp and naming the license.
- `build-site.sh`: makes "drop an audio file in the folder" enough, by staging each loose file
  as its own release.
- A test harness that runs the real images: build, web server and player tests, plus a weekly
  check that merges the newest Faircamp release and runs everything.
- AAC: `.m4a` files are read and published like any other audio, whether they hold AAC or ALAC
  (the codec decides, not the extension). They stream as Opus and MP3 like everything else, or
  as the `.m4a` itself with `streaming_quality: original` (typed `audio/mp4`).
- ffmpeg and ffprobe run on catalog files with only plain-file access (`-protocol_whitelist
  file,pipe`), a deadline and a cap on what is read back.
- A raw `.aac` file now fails the build with instructions to wrap it as `.m4a`.
- Unit tests for the Rust core run in CI (`docker build --target test`).
- A picture embedded in the tags of a mix loose in the catalog root is used as its cover (Faircamp
  only reads `cover.jpg` / `cover.png`, so the builder extracts it).

### Changed

- The web image no longer announces the nginx version, logs Cloudflare's `CF-Connecting-IP` (the
  last field of each access-log line), and sends `Cache-Control: no-cache` for audio so browsers
  revalidate it: a replaced mix keeps its address, and would otherwise be served stale.
- The build log's version line and the generator tags in built sites no longer say "unknown
  revision". The log starts with `fairmixes <commit>, based on Faircamp 2.0.2 (...)`; generator
  tags read `Faircamp 2.0.2 (fairmixes <commit>)`, so Faircamp stays credited and the revision
  that built the site is known. CI passes the commit into the image build.
- The footer signature names fairmixes (with its own mark) and links to this repository, so a
  visitor can find the source of the software serving the site. Faircamp stays credited next to
  it ("based on Faircamp 2.0", linked to faircamp.org), and `disable_faircamp_signature` still
  removes both.
- The listen button says "Resume" instead of "Listen" when the track would continue from a
  position: a saved one, a `#t=` in the address, or where it was paused. The word comes from a
  fork-only table (`translations/src/fairmixes.rs`) with English as the fallback; add a language
  by adding one line there.
- The AAC download format is an `.m4a` (MP4 container, 256 kbit/s, index first so it can be
  seeked, cover art embedded) instead of raw ADTS `.aac`.

### Fixed

- Resuming after an interruption goes back to where it happened, even when the browser has reset the audio to the
  start in the meantime (seen in an in-app browser). A tap on play does the same.
- `stalled` is no longer reported for a start that is only slow, or when the visitor seeks just after starting.
- Some Safari builds report the end of an Opus stream about 3 ms after it starts (no error, healthy server),
  so every play ended at once. The player now notices playback that ends within 500 ms of starting, drops
  that source and loads the next one (the mp3), carrying on from the same position; it reports
  `fallback:<format>` as a `fail` event.
- The playhead is redrawn 4 times a second, and not while the page is hidden, instead of 24 times a second.
- The offline service worker no longer answers for audio that was not downloaded: the browser fetches it
  itself, as before the offline feature. iOS Safari plays audio unreliably when a worker is in the way
  (play and stop within a second, position back at 0). Downloaded audio is still served by the worker.
- A browser that refuses `play()` no longer leaves the button spinning for ever: it goes back to Listen
  (or Resume) and the refusal is reported.
- The site no longer disappears while the builder rebuilds it: Faircamp empties its build directory
  first, so every rebuild (every few minutes) made pages 404 and could cut a stream in flight. Each
  build now goes into its own directory and `build` is a symlink switched to it with one rename; the
  previous version stays until the next run. A failed build still publishes nothing.
- The web image served Opus streams as `application/octet-stream` (nginx's `mime.types` has no
  Opus entry), which `nosniff` then made final.

### Documentation

- Fork README with attribution; this changelog and `CONTRIBUTING.md` rewritten for the fork;
  `CODE_OF_CONDUCT.md` reports go to this project's maintainers, not Faircamp's; notices on the
  Faircamp documents that remain; [`fairmixes/CHANGES-FROM-UPSTREAM.md`](fairmixes/CHANGES-FROM-UPSTREAM.md)
  lists every upstream file we modified.

### Known issues

- None known. A two-hour stereo AAC mix builds cold in under three minutes within a 2 GiB memory
  limit (measured 2026-12-16).
