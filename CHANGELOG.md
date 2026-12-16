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

### Fixed

- The web image served Opus streams as `application/octet-stream` (nginx's `mime.types` has no
  Opus entry), which `nosniff` then made final.

### Documentation

- Fork README with attribution; this changelog and `CONTRIBUTING.md` rewritten for the fork;
  `CODE_OF_CONDUCT.md` reports go to this project's maintainers, not Faircamp's; notices on the
  Faircamp documents that remain; [`fairmixes/CHANGES-FROM-UPSTREAM.md`](fairmixes/CHANGES-FROM-UPSTREAM.md)
  lists every upstream file we modified.

### Known issues

- An `.m4a` or `.aac` file is published as a release with no tracks and no error. This is how
  Faircamp 2.0.2 behaves; fixing it is the next piece of work.
