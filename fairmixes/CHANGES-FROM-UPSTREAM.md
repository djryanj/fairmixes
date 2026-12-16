# Changes from upstream

fairmixes is a modified version of [Faircamp](https://codeberg.org/simonrepp/faircamp), by
Simon Repp and contributors, licensed AGPL-3.0-or-later. This file is the notice of what was
modified (AGPL-3.0 section 5a). Based on Faircamp **2.0.2** (`728f11c1`). Last updated 2026-12-15.

## Upstream files we modified

| File | Change |
|---|---|
| `README.md` | A fork notice and attribution above Faircamp's own README, which follows it unchanged |
| `renderer/assets/player.js` | Resume playback: saves the position of tracks over 10 minutes in `localStorage` and reopens the player there |

New files, none of which exist upstream, are everything under `fairmixes/`, plus `CLAUDE.md`,
`.github/`, `.devcontainer/` and `.gitattributes`. Upstream's `REUSE.toml` gained one annotation
covering them. No upstream file has been deleted or renamed.

## Keeping this file true

Any commit that changes a file Faircamp ships adds it to the table, with the reason. The
upstream-merge canary workflow depends on this list staying short.
