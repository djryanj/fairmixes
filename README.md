<!--
    SPDX-FileCopyrightText: 2026 fairmixes contributors
    SPDX-License-Identifier: CC0-1.0
-->

# fairmixes

**A fork of [Faircamp](https://codeberg.org/simonrepp/faircamp) for publishing long DJ mixes.**

Point it at a folder of audio files and it builds a complete, database-free static website:
players, downloads and feeds. fairmixes adds what a mix of an hour or more needs, and
packages the build for running safely in a container.

## Built on Faircamp

fairmixes exists because of [Faircamp](https://faircamp.org), the static site generator for
audio producers created by **Simon Repp and contributors**. Nearly everything here is their work:
the site generator, the player, the audio processing, the themes and the documentation of how to
use them. It is a fork, which the AGPL makes possible, and not a replacement.

- If you make albums or tracks rather than long mixes, use
  **[Faircamp itself](https://faircamp.org)**. It is the project to support.
- fairmixes is **not** Faircamp, and is not endorsed by or affiliated with its authors. Report
  problems with Faircamp itself to [Faircamp](https://codeberg.org/simonrepp/faircamp); report
  problems with this fork here.
- Faircamp's credits are in [`CREDITS.md`](CREDITS.md), kept as they are. Faircamp's own
  release notes are at <https://faircamp.org/changes/>.
- Every file Faircamp ships that we changed is listed in
  [`fairmixes/CHANGES-FROM-UPSTREAM.md`](fairmixes/CHANGES-FROM-UPSTREAM.md), together with the
  Faircamp version this fork is based on (currently **2.0.2**).
- Sites built with fairmixes show a footer signature naming fairmixes (linked to this
  repository) and "based on Faircamp" (linked to faircamp.org), and keep Faircamp's generator
  tag. A site owner can switch the signature off in their manifest, as in Faircamp.

## What this fork adds

- **Resume playback.** Leave the page and come back, and a long mix (over 10 minutes) reopens
  where you stopped. It uses your browser's own `localStorage`; nothing is sent anywhere.
- **Offline listening.** Download a mix once and it plays with no network at all (a plane, a tunnel)
  from the browser's own storage: no app, no SD card. The browser decides how much it may keep;
  Safari on iPhone may clear it after a week without use unless the site is added to the Home Screen.
- **A player that reconnects.** If the server restarts or the connection drops for longer than
  the audio already buffered lasts, the player picks up again by itself at the same position.
- **Listen counts, without tracking people.** While a mix plays, the player tells the site it came
  from that a listen is happening (start, a heartbeat every 30 s, stop) with a random id that
  exists only for that page load. Nothing is stored in the browser or sent to a third party;
  the web server counts from its own log. [How it works and what it records](fairmixes/docs/LISTEN-TRACKING.md).
- **AAC / `.m4a` support.** Faircamp 2.0.2 publishes an `.m4a` as an empty release; here it is read
  like any other audio, can be streamed as it is, and the AAC download is a proper, seekable MP4.
- **Two hardened container images**, strictly separated, for running in Kubernetes
  ([`fairmixes/docker/`](fairmixes/docker/)):
  - `fairmixes-builder`: Faircamp plus ffmpeg. It parses audio it did not write, so it runs with
    no network, a read-only root filesystem and one writable folder.
  - `fairmixes-web`: nginx serving the result, with nothing else in it.
- **A test suite** that runs the real images ([`fairmixes/harness/`](fairmixes/harness/)).

The changes made so far are in [`CHANGELOG.md`](CHANGELOG.md).

## Using it

The images are published to `ghcr.io/djryanj/fairmixes-builder` and
`ghcr.io/djryanj/fairmixes-web`. The builder reads a catalog folder (each loose audio file
becomes a mix, or use folders with Faircamp manifests), writes the site to an output folder, and
exits. The web image serves that folder. To build Faircamp itself without containers, see
[`BUILD.md`](BUILD.md); how to use Faircamp's manifests and settings is in its
[user guide](docs/index.md) and at <https://faircamp.org/docs>.

How the fork is organised: [`fairmixes/docs/ARCHITECTURE.md`](fairmixes/docs/ARCHITECTURE.md),
[`fairmixes/docs/FEATURES.md`](fairmixes/docs/FEATURES.md) and [`CLAUDE.md`](CLAUDE.md).

## How it is made

Much of the code and documentation of this fork is written with the help of an AI coding
assistant (Anthropic's Claude, through Claude Code), directed by the maintainer, with every
change covered by tests that run in CI. Commits made that way carry a `Co-Authored-By` line.
Faircamp's own contribution policy asks contributors not to use LLM tools, and we respect that:
changes made here are not sent upstream (see [`CONTRIBUTING.md`](CONTRIBUTING.md)).

## Staying close to upstream

This repository keeps Faircamp's full history. The `upstream` branch mirrors its release tags,
each new release is merged into `main`, and a weekly CI job tries that merge and runs the whole
suite ([`fairmixes/docs/UPSTREAM-MERGES.md`](fairmixes/docs/UPSTREAM-MERGES.md)).

## License

Faircamp is licensed under the **GNU Affero General Public License v3.0 or later**, and so is
this fork; see [`LICENSES/`](LICENSES/). Copyright in Faircamp's code remains with Simon Repp and
its contributors (see the SPDX header of each file). Files added by this fork carry "fairmixes
contributors" as copyright holder, recorded in [`REUSE.toml`](REUSE.toml). The source of every
published image is this repository.
