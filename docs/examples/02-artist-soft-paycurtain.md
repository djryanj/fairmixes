<!--
    SPDX-FileCopyrightText: 2023-2026 Simon Repp
    SPDX-License-Identifier: CC0-1.0
-->

# Artist site with soft paycurtain

A fictional Darksynth producer with the pseudonym *Electric Curtain* that has
many singles, who on their faircamp site offers downloads behind a soft
paycurtain, that is, asking for payment for downloads through third party
platforms, which are however not technically enforced.

This is how their site directory looks like:

```folder_example
Electric Curtain Website/ -- Site directory
    site.eno -- Site manifest
    Electric Curtain/ -- Artist directory
        artist.eno -- Artist manifest
        abstractsyntaxthreat.png
    2023/
        Enter the Maze/ -- Track directory
            track.eno -- Track manifest
            enterthemaze.png
            enterthemaze.wav
    2022/
        Network Angst/ -- Track directory
            track.eno -- Track manifest
            networkangst.png
            networkangst.wav
        Dark Cybernetic Beings/ -- Track directory
            track.eno -- Track manifest
            darkcyberneticbeings.png
            darkcyberneticbeings.wav
    2021/
        ...
    Collaborators/
        Die Arbeit der Nacht/ -- Artist directory
            artist.eno -- Artist manifest
        Miley Vaniley/ -- Artist directory
            artist.eno -- Artist manifest
```

## Site manifest (Electric Curtain Website)

```eno
title: Electric Curtain
base_url: https://example.com

> To save bandwidth and storage, the artist here reduces the
> streaming quality for all tracks a little bit.
track.streaming_quality: frugal

track.download_access: paycurtain

> These settings apply to all tracks, here we just set
> the download format for all of them. As each of them
> has a different price, that setting is individually set
> in each of the .eno files alongside the releases.
track.download_formats:
- flac

> For each release these two payment options will be shown,
> as the settings here apply to all tracks
-- track.payment_info
Option 1: Pay via [ko-fi](https://ko-fi.com/electriccurtainisfiction)

Option 2: Pay via [paypal](https://paypal.me/electriccurtainisfiction)
-- track.payment_info

> The dark theme with high dynamic range (= deep black) nicely fits the darkness of the music
artist.theme.mode: dark

artist.theme.dark:
background_alpha = 36
background_image = abstractsyntaxthreat.png
dynamic_range = 100

> There are no true global settings in faircamp yet (as of 2.0),
> so we need to repeat the theme as a track default as well
track.theme.mode: dark

track.theme.dark:
background_alpha = 36
background_image = abstractsyntaxthreat.png
dynamic_range = 100
```

## Artist manifest (Electric Curtain)

```eno
permalink: electric-curtain

> This is an artist page for Electric Curtain only,
> so we declare this artist page the homepage
homepage

> On the page we stylize the name with upside-down pentagrams, because.
name: ⛧ Electric Curtain ⛧

> In audio file metadata the artist is always listed without the upside-down
> pentagrams, so we need to create an association via the aliases setting
aliases:
- Electric Curtain

> Any track that has artist metadata matching one of
> the two false aliases below will be associated with this artist.
false_aliases:
- Electric Curtain feat. Miley Vaniley
- Electric Curtain × Die Arbeit der Nacht

-- more
Hailing from the small town of Welkenraedt, Electric Curtain sucks you into
a gigantesque dystopian world of hard and harsh bass-driven synth.

Support me on [ko-fi](https://ko-fi.com/electriccurtainisfiction)
-- more
```

## Artist manifest (Die Arbeit der Nacht)

```eno
name: Die Arbeit der Nacht

> This artist has their own website, so we link their name to their
> website where it appears on the site
external_page: https://...

> One track features Die Arbeit der Nacht, and through an alias
> we correctly associate it with them.
false_aliases:
- Electric Curtain × Die Arbeit der Nacht
```

## Artist manifest (Miley Vaniley)

```eno
name: Miley Vaniley

> This artist has no external website to link to, but we don't want
> a dedicated artist page for them on this site, so we deactivate
> local page generation for them
local_page: no

> One track features Miley Vaniley, and through an alias
> we correctly associate it with them.
false_aliases:
- Electric Curtain feat. Miley Vaniley
```

## Track manifest (Enter the Maze)

```eno
cover: enterthemaze.png
cover_description: Enter the maze
permalink: enter-the-maze
price: 4+ USD
release_date: 2023-05-15
```

## Track manifest (Network Angst)

```eno
cover: networkangst.png
cover_description: A 56k modem in neon colors
permalink: network-angst
price: 0+ USD
release_date: 2022-12-20
```

## Track manifest (Dark Cybernetic Beings)

```eno
cover: darkcyberneticbeings.png
cover_description: An abstract depiction of a crowd of people in a backalley, like in matrix, but more sinister
permalink: network-angst
price: 0+ USD
release_date: 2022-09-02
```
