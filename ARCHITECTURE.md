<!--
    SPDX-FileCopyrightText: 2022-2026 Simon Repp
    SPDX-License-Identifier: CC0-1.0
-->

# Architectural Notes

> These are **Faircamp's** architectural notes, describing the code this project forked, kept as
> Faircamp published them. What fairmixes adds, and how it is run, is in
> [`fairmixes/docs/ARCHITECTURE.md`](fairmixes/docs/ARCHITECTURE.md).

This file documents design decisions/thoughts that are not necessarily trivial
to arrive at, so they don't have to be thought through over and over again.
Also if changes becomes necessary the thinking process can start from an
already documented thought process, instead of starting at zero.

## Behavior around release and track extras

Release extras are by default bundled inside release downloads (zip archives).
If bundled release extras and track extras are enabled, track extras will
be included inside release downloads.

The presence of release and track extras can cause downloads (archive or
seperate) to be generated even if there are no download formats
(release_downloads/track_downloads) configured (!).

## Client-side scripting does not use ESM

None of the client-side JavaScript in faircamp uses `<script ... type="module">` in its inclusion.
The reason for this is that scripts included with `type="module"` are subject to CORS browser
security, and therefore cannot be included directly from disk through the `file://` protocol.
A build generated with `--no-clean-urls` primarily makes sense for local, disk-only consumption,
but this only works if scripts can still run, and that necessitates working without `type="module"`
(otherwise everyone would need to browse their local faircamp build with a server, always).

## "Defaults" vs. "Settings": It's complicated

Since 2.0, Faircamp generally uses the term "setting" to refer to anything
that can be configured/set in manifests. In some places we also need to
differentiate though: Settings that are directly set on an object
(artist, track, etc.) are not the same as the ones we can set for it on one
of its parents. These are a subset and we usually call them "defaults".
However, on a multitrack there are settings that apply both locally to the
multitrack and as defaults for its tracks, blurring the line between defaults
and settings. In the codebase there are some inconsitencies in that regard
therefore. The current idea is to talk about "settings" as much as possible
in the user-facing parts (user interface) to avoid the confusion when it
comes to settings that are "both settings and defaults", while keeping the
technical differentiation more hidden in the code, where we need to
differentiate for technical reasons.

## Different artists may share the same alias

A catalog may have the following explicitly defined artists next to each other:

- "Alice" (name) with an alias "Alice (feat. Bob)"
- "Bob" (name) with an alias "Alice (feat. Bob)"

This allows both "Alice" and "Bob" to exist and be assigned to a track with
metadata storing an artist "Alice (feat. Bob)".

## Heuristic audio metadata

If the names of most audio files (or track directories) in a multitrack
release have a common and consistent numbering pattern, track number and
title metadata is extracted from the filename. This metadata is used as
fallback if there is no track number or title metadata in the audio file tag
data itself.

For instance: A release with the track filenames "1. Alice Song" and "2. Bob
Song" will result in track #1 "Alice Song" and track #2 "Bob Song". A release
with the track filenames "1 Good Example" and "3 Things I wanted to tell you"
won't (track numbers do not consistently increase). A release with the track
filenames "01 - Foo" and "02  Bar" won't (inconsistent separator), but if
there were a larger number of tracks in the release and only a certain amount
of the tracks had a "wrong" separator that would be tolerated and
"  " considered a separator exceptionally although the others would for
instance be " - ".

## Heuristic to pick a cover image when there are multiple images

The file name without extension is taken and made lowercase. If
it equals "cover" it's our first pick, followed by "front", then
"album". If there are e.g. both "cover.jpg" and "cover.png" in
the directory it's going to be a random pick between the two,
same thing if none of our "special" strings appear, then we just
randomly pick the first image we iterate over.

## Permalink conflicts are never automatically solved

Faircamp does not automatically resolve permalink conflicts because doing so
might inadvertently break links that people out on the web are already
using.

## Procedural covers are still an open design process

Procedural covers in 1.x used transparency and adaptively rendered dark/light
variants to dynamically blend into the theme at runtime: The foreground being
mostly opaque, thin lines using the theme's foreground color. The background
being a solid foreground color fill with very low opacity, creating a thin
veil that frames the cover. With covers being 90% see-through the theme
colors also bled into the cover images, as if they were part of it, further
making the covers blend in.

Adaptive theming and the need for opaque cover images (mandated e.g. by itunes
podcast spec) would have made it very costly and complex to keep up with this
approach, so we abadoned it in 2.0. We now use fully opaque cover images
whose color scheme is baked in (a cover image is either dark or light, it
can't be both). When we generate the site they are now treated 100% like
regular user-supplied covers, meaning it's a fully opaque raster graphic and
always the same regardless of the theme (a dark procedural cover stays dark
when the user dynamically toggles to the light theme).

The current deficiencies with this are: Procedural covers are just a solid
rectangles with some linework on top, which visually only works if the colors
match the theme perfectly (but there is no connection between the two
anymore). We now need more complex procedural graphics with texture,
differentiated greys and dynamic range, including procedural coloring
options, including multi-hue graphics.

Another angle from which we should approach this is making covers fully
optional, instead displaying very simple, purely css placeholder frames
(see the respective TODO notes in the codebase) when procedural cover
generation is disabled (which is not a supported option yet).

## Reference reading on single vs. multiple enclosures

As faircamp renders RSS feeds for data where one *item* (in the RSS sense) is
associated with multiple tracks (which would logically map to multiple
*enclosures* in the RSS sense) the question of the permissibility of multiple
enclosures per item became relevant. These are three posts that provided good
insight on the question, for future reference:

Dave Winer – One enclosure per item or multiple?: http://scripting.com/2017/05/21/oneEnclosurePerItemOrMultiple.html
The RSS Blog – Multi-Enclosures, Part I: https://rssweblog.com/?guid=20070520140855
The RSS Blog – Multi-Enclosures, Part II: https://rssweblog.com/?guid=20070522234541

## Steps to determine the artists of at multitrack release

Faircamp uses the following cascade of conditions to determine the artists of
a multitrack release, with the first that applies outranking the ones below
in priority:

- Explicitly specified `artists` in the manifest are considered first
- Any `Album Artist` tag encountered on one of the audio file(s) in the
  release adds the given artist to the multitrack artists
- If no `Album Artist` tag is present on any track, the artist encountered in
  the `Artist` tag on the highest number of tracks will be the release artist.
  In case of a tie, all artists with the same highest number of track
  appearances will become release artists.

## Track numbers considered an optional, explicit choice

Two key considerations:
- Let's say you have a podcast with explicitly numbered episodes and you set
  episode #13 as offline or unlisted because you need to revoke it due to
  content licensing issues. In this case it would be very unwelcome to you if
  Faircamp just accounted for the gap in numbering by shifting all following
  episode numbers down by one.
- Likewise, if you have an album and need to temporarily set a track offline
  or unlisted due to a mistake, you also wouldn't want numbering to
  temporarily shift due to that.

A less critical consideration:
- If an artist has the preference to generally not number their tracks,
  instead generally opting for an alphabetical publication of tracks, it
  would be unwelcome for Faircamp to just assign and display numbers that
  aren't present in the source data at all. Although numbering can be
  configured to not be shown, it would be better if Faircamp recognized the
  intent from the source data alone.

The above-described scenarios imply that it's probably best not to have
Faircamp automatically assign and display track numbers, instead letting
artists and site operators assign them via tags, through the `number`
manifest setting on tracks, and through implied numbering in the filenames,
and if that's used, Faircamp automatically picks it up.

As a future perspective, an "auto-number" setting of sorts could be
considered, although this might be more tricky to do than it sounds (both in
terms of implementation and designing/exposing it in a way that is
intuitively understandable from a user perspective).

## Visibility considerations around unlisted entities

A visitor that views an unlisted entity is made aware of it through
an "Unlisted" badge next to the title or name, hinting at the fact that it is
unwanted for the thing to be publicly shared.

### Unlisted artists ...

- are never linked to in an attribution for a multitrack or track
- still appear in attributions for a multitrack or track (by name only) – this
  is an inherent property of the multitrack/track
- are not featured in browse/search

### Unlisted catalogs ...

- are not featured in browse/search
- generally exist in isolation, there's nowhere else for them to appear

### Unlisted multitracks ...

- are not listed on artist and catalog pages
- are not featured in browse/search
- do not appear in feeds and playlists

### Unlisted tracks ...

- are not displayed on artist and catalog pages
- are not displayed in the track listing when part of a multitrack
- are not included in download archives for a multitrack
- are not featured in browse/search
- do not appear in feeds and playlists

## What speaks against a setting for auto-creating artists/artist pages?

This is not necessarily a "we never ever want that" conclusion, but a memo
that such a feature would come with a bunch of inherently tough design
issues (and the list below does not claim to be exhaustive!).

- If there are three unlisted releases by the same artist, do we auto-create
  the artist? Do we create it as unlisted?
- Permalink conflicts: If the artist is auto-created we can't adjust its
  permalink, so we'd need to manually create that artist again.
- Duplicates: If an artist has different aliases, artist auto-creation begins
  creating various pages/instances of the same artist, potentially without us
  realizing for a long while?
- Another problem with auto-creation of anything is that it's hard to reason
  about various properties that need to be "derived" in the initialization.
  For instance, which theme do we use for an artist that is auto-created when
  it exists on a release? The one the site specifies as universal or artist
  default? The one the release uses? The one that is set as artist default in
  the site group the release sits in?
