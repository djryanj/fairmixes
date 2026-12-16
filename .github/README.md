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
  it in Kubernetes: [`fairmixes/docker/`](../fairmixes/docker/).

Everything else is Faircamp, unchanged. The exact list of upstream files we modified, and the
upstream version we are based on, is in
[`fairmixes/CHANGES-FROM-UPSTREAM.md`](../fairmixes/CHANGES-FROM-UPSTREAM.md). Upstream's own
README, documentation, changelog and credits are kept as they are:
[`README.md`](../README.md), [`CREDITS.md`](../CREDITS.md), [`CHANGELOG.md`](../CHANGELOG.md).
Sites built with fairmixes keep Faircamp's footer signature (a link to faircamp.org) and
generator tag, as Faircamp itself does by default.

## Staying close to upstream

This repository keeps Faircamp's full history. The `upstream` branch mirrors its release tags
(currently 2.0.2) and each new release is merged into `main`; a weekly CI job tries that merge
and runs the whole test suite. Where a change could be useful to everyone, the aim is to offer
it back to Faircamp. See [`CLAUDE.md`](../CLAUDE.md) and
[`fairmixes/docs/`](../fairmixes/docs/) for how the fork is run.

## Using it

Both images are built by CI. The builder reads a folder of audio (loose `.mp3`, `.flac`, `.wav`,
`.ogg`, `.opus`, `.aif` files each become a mix, or folders with Faircamp manifests), writes a
static site to an output folder, and needs no network. The web image serves that folder. For
building and running Faircamp itself without containers, see upstream's
[`BUILD.md`](../BUILD.md).

## License

Faircamp is licensed under the **GNU Affero General Public License v3.0 or later**, and so is
this fork; see [`LICENSES/`](../LICENSES/). Copyright of the Faircamp code remains with Simon
Repp and its contributors (see the SPDX headers in each file). Files added by this fork carry
`fairmixes contributors` as copyright holder in [`REUSE.toml`](../REUSE.toml). Source for every
published image is this repository.
