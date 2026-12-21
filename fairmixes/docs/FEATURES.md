# Features

Built on [Faircamp](https://codeberg.org/simonrepp/faircamp); see `../CHANGES-FROM-UPSTREAM.md`
for exactly what differs.

## Roadmap (in order)

1. **Bootstrap**: repo, upstream history, docs, devcontainer, image CI, both images verified (a real build under the production restrictions). _(done)_
2. **Harness**: fixture generator, baseline tests green on stock 2.0.2, known-gap tests,
   weekly upstream-merge canary. _(done; Rust unit tests arrive with AAC)_
3. **Resume playback** across navigation for long mixes. _(done)_
4. **AAC**: `.m4a` input, AAC downloads in MP4, passthrough streaming. _(done)_
5. **Deploy**: point the deployment manifests at the two images and update the operations docs. _(done)_
5b. **Reconnecting player**: a track whose audio died after the server went away is reloaded at its
   position until it plays again. _(done; found with a restart experiment, see
   `harness/experiments/restart-stream.mjs`; tested in Chromium in CI and in iPhone-shaped WebKit locally)_
6. **Web hardening**: no version in the `Server` header, the visitor's address in the access log
   (Cloudflare's `CF-Connecting-IP`; every hop inside the cluster hides it), audio always
   revalidated. _(in progress)_ Scanner traffic (WordPress, `.env` and `.php` probes) already
   gets a 404 from a static site; blocking it before it reaches the tunnel is a Cloudflare WAF
   rule, which lives in that dashboard, not in this repo.
7. **Listen tracking** _(done; see `LISTEN-TRACKING.md`)_: the player sends play, heartbeat (every 30 s) and end events to a path
   on the same site (`/_l`); nginx answers 204 and writes them to a separate JSON log. No backend,
   no cookie, no storage; the session id exists in memory only. A listen is a session with at
   least 60 s of heartbeats; "in progress" is a heartbeat in the last 60 s. The log is queried
   in the cluster's log store; Prometheus-style series are an option on top. Counts are a lower
   bound (blockers drop beacons), and the beacon must be documented for visitors.
8. **Offline listening** _(built; tested in Chromium with the whole browser offline, not yet in Safari)_ (a PWA, no separate app and no SD card): a service worker caches the
   page shell and a per-mix "download" stores the audio the browser actually chose
   (`audio.currentSrc`) in the browser's own storage, answering range requests itself so seeking
   works. Needs: `navigator.storage.persist()`, a downloads list with sizes and delete,
   resumable downloads, a queue for beacon events made offline. Two facts shape it: a replaced
   mix keeps its audio address (Faircamp's directory hash is not derived from the audio, pinned by
   a test), so a stored download must be validated by ETag or size, not by address; and iOS Safari
   may evict site storage after about a week without use unless the site is on the Home Screen,
   with tighter quotas than Chrome, Edge or Firefox (from memory: check before promising anything).
   Playwright can test this offline in Chromium; Safari cannot be tested here.

   **Design requirement: airplane mode.** The listener is on a plane with no network at all, and
   everything they downloaded must work as if the server did not exist. Tests are written for that
   from the first one, using Playwright's offline mode (`context.setOffline(true)`) after the
   downloads are made, never a stopped server (that is a different failure: a refused connection
   is not the same as no network). At least:
   - cold start offline: a fresh browser context that already holds the service worker and
     storage opens the home page and a downloaded mix's page with no network (and the installed
     app's start page, with a web app manifest);
   - a downloaded mix plays offline, seeks (range requests answered by the worker), and resumes
     from its saved position after a reload and after the browser is closed and reopened;
   - going offline in the middle of playback neither stops nor errors a downloaded mix;
   - a mix that was not downloaded says plainly that it is unavailable offline, and never
     shows a player that fails silently;
   - a download interrupted by losing the network (including mid-file) is kept and resumes
     where it stopped when the network returns, instead of starting over;
   - beacon events made offline are queued and sent when the network returns, and never delay or
     break playback;
   - a download that is stale (the mix was replaced while the listener was online) is detected by
     ETag or size when the network is available, and the stale copy keeps working until then;
   - storage that the browser evicted is noticed (the list shows it missing, playback says so)
     rather than failing silently.
   The page shell must not depend on anything fetched at runtime from the network (fonts, scripts
   and styles are already same-origin, so this holds today; a test keeps it so).

   **Built (see `renderer/assets/offline.js`, `sw.js`; tests in `harness/e2e/offline.spec.mjs`):** all of the above
   but the iOS parts. Known limits: the audio is stored in 1 MiB pieces in the Cache API and served by the
   worker, so a huge mix uses that much storage plus nothing extra; one download is one page (every track on
   it); the offline fallback page and the worker are English only; Safari/iPhone is untested here (WebKit
   handles service workers and range requests differently, and may clear storage), so treat iOS as
   unverified until tried on a device; there is no automatic clean-up of pages visited online beyond
   the worker replacing them as the site changes. The listen beacon is routed around the worker with the static
   routing API (without it, a `stop` sent while leaving a page was lost most of the time in Chromium); a browser
   without that API (Safari, so far as known) may lose the odd `stop`, which the missing heartbeats make up.

## Later / candidates

- Availability (belongs in the deployment manifests): two web replicas with anti-affinity and a
  PodDisruptionBudget, a rolling update instead of recreate. Not yet done.
- Cloudflare edge caching of the HTML, CSS and JS (not audio) so a short origin outage still shows
  the pages.
- Media Session: **built** (metadata, play and pause, skip back 10 s and forward 30 s, seek, position state). Previous
  and next track come with the playlist.
- **Playlist.** A generated `/playlist/` page with every mix as a row, using the existing player (tracks already
  advance within a page), plus a shuffle button and the order and current track kept in `localStorage`; Media Session
  previous and next. A queue across pages was rejected: iOS blocks autoplay after navigation and there would be a gap.
- **Selectable quality.** Faircamp builds only the formats of one tier (standard: Opus 96 and MP3 V5). Emit a labelled
  source per available tier (Opus 48/96/128, MP3 V5/V0, the original), a quality button that swaps the source and keeps
  the position, the choice kept per device, and offline saves using the chosen tier. It also gives listeners a manual
  Opus or mp3 choice.
- **Blips on Firefox for Android.** Heartbeats now carry how often and how long the audio waited for data
  (`w`, `wm`); the playhead is redrawn 4 times a second instead of 24; the watchdog's reloads are reported.
