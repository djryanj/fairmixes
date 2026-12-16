# CLAUDE.md

Working context for Claude Code on this repo. Technical detail is in
`fairmixes/docs/ARCHITECTURE.md`, the roadmap in `fairmixes/docs/FEATURES.md`; this
file is the short version.

## What this is

fairmixes: a fork of [Faircamp](https://codeberg.org/simonrepp/faircamp) (AGPL-3.0) for
publishing long DJ mixes as a static site. Faircamp already works well as a Bandcamp
alternative; this fork fixes what long mixes need.

- GitHub: `djryanj/fairmixes`. Upstream: `https://codeberg.org/simonrepp/faircamp.git`.
- Runs in Kubernetes as a CronJob (builder) plus a Deployment (web). The deployment manifests
  and the operations docs live outside this repo; `CLAUDE.local.md` (untracked) says where.

## Attribution (a license obligation, not a courtesy)

Faircamp is AGPL-3.0-or-later, by Simon Repp and contributors. So:

- Keep every upstream SPDX header and copyright line as it is, including in files we modify.
- List each upstream file we change in `fairmixes/CHANGES-FROM-UPSTREAM.md` in the same commit
  (that file is our AGPL §5a notice).
- `README.md`, `CHANGELOG.md` and `CONTRIBUTING.md` are ours, rewritten for the fork (upstream's
  are in git history); `.gitattributes` keeps upstream merges from overwriting them. Every
  other Faircamp document keeps its text and gets only a fork notice under the title. Leave
  `CREDITS.md`, `LICENSES/` and all SPDX headers alone. See `fairmixes/docs/UPSTREAM-MERGES.md`.
- `CODE_OF_CONDUCT.md`'s enforcement contact is ours; never route conduct reports to Faircamp's
  maintainer.
- Keep Faircamp's own credit in generated sites on by default (the "based on Faircamp" link in
  the footer signature, next to our own fairmixes link, and the generator tag). A site owner may turn the signature off in their own manifest; we never do it
  for them in `build-site.sh`'s generated defaults. Never imply this project is Faircamp or endorsed by its authors.
- New files get covered by the `REUSE.toml` annotation (copyright: fairmixes contributors).

## Decided (do not relitigate without a good reason)

- **Fork, but stay close to upstream.** Upstream's full history is imported. The `upstream`
  branch mirrors upstream release tags; merge them into `main` (merge, not rebase: the repo
  is public). Keep our changes additive and isolated. Our own files live under `fairmixes/`
  (upstream owns `docs/`, `ARCHITECTURE.md`, etc.), so merges stay clean. Do not delete
  upstream crates; build only `faircamp-cli`.
  **Diverge trigger:** if merging an upstream release takes more than about half a day of
  conflict work two releases in a row, or upstream rejects a direction we need, switch to a
  hard fork and record it here.
- **Features:** (1) resume playback across navigation (`renderer/assets/player.js`,
  `localStorage`); (2) AAC: `.m4a`/`.aac` input via ffprobe/ffmpeg, AAC output in an MP4
  container, passthrough streaming through `streaming_quality: original`.
  **Not sent upstream:** Faircamp's contribution policy excludes LLM-assisted work, and this
  project is built with an AI assistant. Respect that; see `CONTRIBUTING.md`.
- **Container-native, two images, strictly separated** (built by `.github/workflows`):
  - `fairmixes-builder`: Faircamp CLI + ffmpeg, no HTTP server. Parses media it did not
    write, so it is the untrusted-input boundary.
  - `fairmixes-web`: pinned unprivileged nginx serving the builder's output. No ffmpeg, no
    Faircamp, no build tools.
- **Security model** (matches the live `mixes` namespace; keep it that way): uid/gid 101,
  `runAsNonRoot`, read-only root filesystem, `capabilities: drop ALL`,
  `allowPrivilegeEscalation: false`, seccomp `RuntimeDefault`, no service-account token,
  default-deny NetworkPolicy (the builder has no network at all), catalog mounted read-only,
  one writable output path. A malformed input must fail the build and publish nothing.
  ffmpeg/ffprobe run with `-protocol_whitelist file,pipe`, a timeout and an output cap.
- **Faircamp's `.m4a` is ambiguous:** ALAC also uses it. Dispatch on the probed codec, never
  on the extension.

## How to work in this repo

- **Test-driven.** Write the failing test first, see it fail for the right reason, then make
  it pass. Three layers (see `fairmixes/docs/ARCHITECTURE.md`): Rust unit tests in `core`,
  golden build tests that run the real builder image on generated fixtures, Playwright
  end-to-end tests of the player. **Passing unit tests is not done**: the end-to-end layer
  against a real built site is the bar. Fixtures are generated with ffmpeg, never committed
  as binaries.
- **Baseline first.** Characterization tests of stock upstream behaviour must be green on
  unmodified upstream before our first patch; they are also what we run on every upstream
  merge.
- Work in the devcontainer (`.devcontainer/`); don't assume host tooling.
- No comments explaining _what_ code does, only non-obvious _why_. No abstractions, flags or
  error handling for cases that can't occur yet.
- **Git:** changes go through PRs on GitHub; conventional commits (`feat(player): …`,
  `fix(core): …`, `chore: …`). **Never work on a branch whose upstream is `main`**: branch
  with `git switch -c my-branch --no-track main`, and before every commit check that
  `git rev-parse --abbrev-ref --symbolic-full-name @{u}` errors or prints
  `origin/<this branch>`, never `origin/main`. Never commit to or push `main` directly.
- **Windows checkouts:** `.gitattributes` forces LF. Upstream uses `include_bytes!` with exact
  sizes (the favicon), so CRLF breaks the build; the repo sets `core.autocrlf=false` locally.
- Both images are Alpine (see `fairmixes/docs/ARCHITECTURE.md`, "Base images"). The binary
  `cargo install` produces is `faircamp-cli`; the image renames it `faircamp`.
- Image base images are pinned by digest; Renovate keeps them and the upstream version current.

## When something changes

- Deployment, image names/tags, env vars or the security model change: also update the
  deployment manifests and the operations docs, each by its own PR (see `CLAUDE.local.md`).
- Check facts against the live system before writing them down.
- **Keep this repo free of private infrastructure details:** no hostnames, internal repo
  names, cluster or node names, addresses or secrets, in code, docs, comments, commit messages
  or PR text. It is public. Put those in `CLAUDE.local.md`, which is never committed.
