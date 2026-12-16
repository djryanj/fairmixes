<!--
    SPDX-FileCopyrightText: 2021-2026 Simon Repp
    SPDX-License-Identifier: CC0-1.0
-->

# fairmixes

**A fork of [Faircamp](https://codeberg.org/simonrepp/faircamp) for publishing long DJ mixes.**

fairmixes is built on Faircamp, the static site generator for audio producers created by
**Simon Repp and contributors**. Faircamp does the hard part (turning a folder of audio into a
complete, database-free website with players, downloads and feeds), and works well as a
Bandcamp alternative. All of that is their work. If you make albums or tracks rather than long
mixes, use [Faircamp itself](https://faircamp.org): it is the project to support.

> This repository is **not** Faircamp and is not endorsed by or affiliated with its authors.
> Please send Faircamp questions and bug reports upstream, not here, unless they only
> reproduce in this fork.

## What this fork changes

Faircamp is album-centric. Long mixes need a few things it does not do, so this fork adds:

- **Resume playback.** Leave the page and come back, and a long mix (over 10 minutes) reopens
  where you stopped. Plain browser `localStorage`, nothing sent anywhere.
- **AAC / `.m4a` input and output.** _(in progress; stock Faircamp currently publishes an
  `.m4a` as an empty release)_
- **Two hardened container images** (a builder and a web server, strictly separated) for running
  it in Kubernetes: [`fairmixes/docker/`](fairmixes/docker/).

Everything else is Faircamp, unchanged. The exact list of upstream files we modified, and the
upstream version we are based on, is in
[`fairmixes/CHANGES-FROM-UPSTREAM.md`](fairmixes/CHANGES-FROM-UPSTREAM.md). Faircamp's own README follows below; its [credits](CREDITS.md) and [changelog](CHANGELOG.md)
are kept as they are.
Sites built with fairmixes keep Faircamp's footer signature (a link to faircamp.org) and
generator tag, as Faircamp itself does by default.

## Staying close to upstream

This repository keeps Faircamp's full history. The `upstream` branch mirrors its release tags
(currently 2.0.2) and each new release is merged into `main`; a weekly CI job tries that merge
and runs the whole test suite. Where a change could be useful to everyone, the aim is to offer
it back to Faircamp. See [`CLAUDE.md`](CLAUDE.md) and
[`fairmixes/docs/`](fairmixes/docs/) for how the fork is run.

## Using it

Both images are built by CI. The builder reads a folder of audio (loose `.mp3`, `.flac`, `.wav`,
`.ogg`, `.opus`, `.aif` files each become a mix, or folders with Faircamp manifests), writes a
static site to an output folder, and needs no network. The web image serves that folder. For
building and running Faircamp itself without containers, see upstream's
[`BUILD.md`](BUILD.md).

## License

Faircamp is licensed under the **GNU Affero General Public License v3.0 or later**, and so is
this fork; see [`LICENSES/`](LICENSES/). Copyright of the Faircamp code remains with Simon
Repp and its contributors (see the SPDX headers in each file). Files added by this fork carry
`fairmixes contributors` as copyright holder in [`REUSE.toml`](REUSE.toml). Source for every
published image is this repository.

---

_Everything below this line is Faircamp's own README, unchanged._

# Faircamp

**A static site generator for audio producers**

Point Faircamp to a folder hierarchy containing your audio files. Within
minutes, Faircamp builds a complete website presenting your work. The
resulting site requires no database, no programming, no maintenance, and is
compatible with virtually every webhost on this planet.

Latest Release: **`2.0.2`** – Visit the [website](https://faircamp.org) to get started.

<img src="https://faircamp.org/readme.jpg?3" alt="Screenshot of a purple-color-themed website presenting an album called 'Not What I Call Bonk Wave - Volume 003 - Disc A - Into The Bonk' by 'Bonk Knob Records'. The most prominent features are big buttons labelled 'Pause', 'Download' and 'Credits', a short synopsis text, smaller buttons labelled 'Copy link', 'M3U Playlist' and 'Embed', a list of tracks decorated with delicate lines resembling waveforms and at the very bottom a YouTube-like control bar for playing/pausing, going to the next track, setting the volume, or seeking in the track. One track is playing, it's name is 'Strange Data'."/>

<small>Featured site: <a href="https://bonkwave.org/music/not-what-i-call-bonk-wave-volume-003-disc-a/" target="_blank">bonkwave.org/music</a></small>

## Documentation

The [website](https://faircamp.org) is the central information hub:

- Feature overview
- Downloads
- Tutorials
- Community resources
- Showcase of sites using Faircamp
- Links to further resources

The [docs](https://faircamp.org/docs) cover specific aspects:

- Usage instructions
- Reference
- Examples
- Information on various topics

## Faircamp 2.0 (2026)

Major developments in 2026 (Faircamp 2.0) were funded by [netidee](https://netidee.at), a campaign by the austrian [Internet Stiftung](https://internetstiftung.at/en/) (see the [project grant website (german)](https://www.netidee.at/faircamp-20) for more details).

![netidee Förderungen](https://faircamp.org/readme_netidee.svg)

## Faircamp 1.0 and beyond (2024-2025)

Major developments (Faircamp 1.0 in 2024 up to Faircamp 1.4 in
2025) have been financed and supported by the European Commission's [Next Generation Internet](https://www.ngi.eu/)
programme through the [NGI0 Entrust](https://nlnet.nl/entrust/) fund established
by [NLnet](https://nlnet.nl/) (see the [project grant website](https://nlnet.nl/project/Faircamp/)
for more details).

## Development

Building Faircamp from source is pretty straight-forward, see the instructions
in [`BUILD.md`](https://codeberg.org/simonrepp/faircamp/src/branch/main/BUILD.md).

Building the docs is also trivial: It's a subcrate located in the
[`docs`](https://codeberg.org/simonrepp/faircamp/src/branch/main/docs) folder in
this repository, just follow its `README.md`.

## Licensing

Faircamp is licensed under the [AGPL-3.0-or-later](https://spdx.org/licenses/AGPL-3.0-or-later.html).

Documentation is licensed under the [CC0-1.0](https://creativecommons.org/publicdomain/zero/1.0/).

Builds generated with Faircamp re-distribute the [Barlow](https://tribby.com/fonts/barlow/) font,
licensed under the [OFL-1.1](https://scripts.sil.org/cms/scripts/page.php?site_id=nrsi&id=OFL).

The Faircamp docs re-distribute the [Fira Mono](https://github.com/mozilla/Fira),
[Stack Sans Headline](https://github.com/DylanYoungKoto/Stack-Sans) and
[Titillium Web](http://nta.accademiadiurbino.it/titillium/) fonts, licensed under the
[OFL-1.1](https://scripts.sil.org/cms/scripts/page.php?site_id=nrsi&id=OFL).
