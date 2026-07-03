<!--
    SPDX-FileCopyrightText: 2021-2026 Simon Repp
    SPDX-License-Identifier: CC0-1.0
-->

# Faircamp

**A static site generator for audio producers**

Point Faircamp to a folder hierarchy containing your audio files. Within
minutes, Faircamp builds a complete website presenting your work. The
resulting site requires no database, no programming, no maintenance, and is
compatible with virtually every webhost on this planet.

Latest Release: **`1.7`** – Visit the [website](https://faircamp.org) to get started.

<img src="https://faircamp.org/readme.jpg?3" alt="Screenshot of a purple-color-themed website presenting an album called 'Not What I Call Bonk Wave - Volume 003 - Disc A - Into The Bonk' by 'Bonk Knob Records'. The most prominent features are big buttons labelled 'Pause', 'Download' and 'Credits', a short synopsis text, smaller buttons labelled 'Copy link', 'M3U Playlist' and 'Embed', a list of tracks decorated with delicate lines resembling waveforms and at the very bottom a YouTube-like control bar for playing/pausing, going to the next track, setting the volume, or seeking in the track. One track is playing, it's name is 'Strange Data'."/>

<small>Featured site: <a href="https://bonkwave.org/music/not-what-i-call-bonk-wave-volume-003-disc-a/" target="_blank">bonkwave.org/music</a></small>

## Documentation

The [website](https://faircamp.org) is the central information hub:

- Feature overview
- Downloads
- Tutorials for Linux, macOS and Windows
- Community resources
- Showcase of sites using faircamp
- Links to further resources

The [docs](https://faircamp.org/docs) cover specific aspects:

- Usage instructions
- Reference
- Examples
- Information on various topics

## Faircamp 2.0 (2026)

Major developments towards Faircamp 2.0 in 2026 are being funded by [netidee](https://netidee.at), a campaign by the austrian [Internet Stiftung](https://internetstiftung.at/en/) (see the [project grant website (german)](https://www.netidee.at/faircamp-20) for more details).

![netidee Förderungen](https://faircamp.org/readme_netidee.svg)

## Faircamp 1.0 and beyond (2024-2025)

Major developments (Faircamp 1.0 in 2024 up to Faircamp 1.4 in
2025) have been financed and supported by the European Commission's [Next Generation Internet](https://www.ngi.eu/)
programme through the [NGI0 Entrust](https://nlnet.nl/entrust/) fund established
by [NLnet](https://nlnet.nl/) (see the [project grant website](https://nlnet.nl/project/Faircamp/)
for more details).

## Development

**Heads-up: From late february to late summer 2026 (tbd) there will be heavy
work and restructuring happening on the main branch.** Please expect bugs
and undefined behavior when building and using faircamp from `main` in that
period. Until announcement of the first 2.0 release candidates it is also
not recommended to report bugs observed on `main` alone - breakage is
likely intentional and/or known for the time being.

Building faircamp from source is pretty straight-forward, see the instructions
in [`BUILD.md`](https://codeberg.org/simonrepp/faircamp/src/branch/main/BUILD.md).

Building the docs is also trivial: It's a subcrate located in the
[`docs`](https://codeberg.org/simonrepp/faircamp/src/branch/main/docs) folder in
this repository, just follow its `README.md`.

## Licensing

Faircamp is licensed under the [AGPL-3.0-or-later](https://spdx.org/licenses/AGPL-3.0-or-later.html).

Documentation is licensed under the [CC0-1.0](https://creativecommons.org/publicdomain/zero/1.0/).

Builds generated with faircamp re-distribute the [Barlow](https://tribby.com/fonts/barlow/) font,
licensed under the [OFL-1.1](https://scripts.sil.org/cms/scripts/page.php?site_id=nrsi&id=OFL).

The faircamp docs re-distribute the [Fira Mono](https://github.com/mozilla/Fira),
[Stack Sans Headline](https://github.com/DylanYoungKoto/Stack-Sans) and
[Titillium Web](http://nta.accademiadiurbino.it/titillium/) fonts, licensed under the
[OFL-1.1](https://scripts.sil.org/cms/scripts/page.php?site_id=nrsi&id=OFL).
