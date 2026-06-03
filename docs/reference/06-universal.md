<!--
    SPDX-FileCopyrightText: 2026 Simon Repp
    SPDX-License-Identifier: CC0-1.0
-->

# Universal settings

Settings that exist and work exactly the same way on different entities of a
faircamp site can be assigned to all of them in a single, concise
declaration, and these are called universal settings.

For instance: Artists, catalogs, multitrack releases and tracks all share the
same theme settings, therefore these settings can be assigned to all of them
at once (as a default, usually at the site level) with such a declaration:

```eno
*.theme.mode: dark
```

... which is functionally the same as this:

```eno
artist.theme.mode: dark
catalog.theme.mode: dark
multitrack.theme.mode: dark
track.theme.mode: dark
```

## Universal scope varies per option

Some universal settings apply only to some entities, for instance only to
multitrack releases and tracks, and some can take effect as a local and
default setting at the same time. For instance, within a multitrack manifest:

```eno
*.download_formats:
- opus
- flac
```

... is functionally the same as this:

```eno
multitrack.download_formats:
- flac
- opus

track.download_formats:
- flac
- opus
```

... and it means:

1. Set the download formats flac & opus for this multitrack release as a local setting
2. Set the download formats flac & opus as a default setting for all tracks in this multitrack release

Consequently, the download formats can still be changed for specific tracks in
the multitrack release by setting the [ref:track.download_formats] setting in
their respective manifests, each overriding the universal default setting.

## universal.artists @setting @universal

Universally declares the following settings:
- [ref:multitrack.artists]
- [ref:track.artists]

## universal.copy_link @setting @universal

Universally declares the following settings:
- [ref:artist.copy_link]
- [ref:catalog.copy_link]
- [ref:multitrack.copy_link]
- [ref:track.copy_link]

## universal.download_access @setting @universal

Universally declares the following settings:
- [ref:multitrack.download_access]
- [ref:track.download_access]

## universal.download_codes @setting @universal

Universally declares the following settings:
- [ref:multitrack.download_codes]
- [ref:track.download_codes]

## universal.download_formats @setting @universal

Universally declares the following settings:
- [ref:multitrack.download_formats]
- [ref:track.download_formats]

## universal.download_links @setting @universal

Universally declares the following settings:
- [ref:multitrack.download_links]
- [ref:track.download_links]

## universal.embedding @setting @universal

Universally declares the following settings:
- [ref:multitrack.embedding]
- [ref:track.embedding]

## universal.extra_downloads @setting @universal

Universally declares the following settings:
- [ref:multitrack.extra_downloads]
- [ref:track.extra_downloads]

## universal.extras_label @setting @universal

Universally declares the following settings:
- [ref:multitrack.extras_label]
- [ref:track.extras_label]

## universal.feeds @setting @universal

Universally declares the following settings:
- [ref:artist.feeds]
- [ref:catalog.feeds]
- [ref:multitrack.feeds]

## universal.local_page @setting @universal

Universally declares the following settings:
- [ref:artist.local_page]
- [ref:catalog.local_page]
- [ref:multitrack.local_page]
- [ref:track.local_page]

## universal.m3u @setting @universal

Universally declares the following settings:
- [ref:artist.m3u]
- [ref:catalog.m3u]
- [ref:multitrack.m3u]

## universal.more_label @setting @universal

Universally declares the following settings:
- [ref:artist.more_label]
- [ref:catalog.more_label]
- [ref:multitrack.more_label]
- [ref:track.more_label]

## universal.payment_info @setting @universal

Universally declares the following settings:
- [ref:multitrack.payment_info]
- [ref:track.payment_info]

## universal.platform_integration @setting @universal

Universally declares the following settings:
- [ref:artist.platform_integration]
- [ref:catalog.platform_integration]
- [ref:multitrack.platform_integration]
- [ref:track.platform_integration]

## universal.podcast.categories @setting @universal

Universally declares the following settings:
- [ref:artist.podcast.categories]
- [ref:catalog.podcast.categories]
- [ref:multitrack.podcast.categories]

## universal.podcast.explicit @setting @universal

Universally declares the following settings:
- [ref:artist.podcast.explicit]
- [ref:catalog.podcast.explicit]
- [ref:multitrack.podcast.explicit]
- [ref:track.podcast.explicit]

## universal.price @setting @universal

Universally declares the following settings:
- [ref:multitrack.price]
- [ref:track.price]

## universal.searchable @setting @universal

Universally declares the following settings:
- [ref:artist.searchable]
- [ref:catalog.searchable]
- [ref:multitrack.searchable]
- [ref:track.searchable]

## universal.theme.cover_generator @setting @universal

Universally declares the following settings:
- [ref:artist.theme.cover_generator]
- [ref:catalog.theme.cover_generator]
- [ref:multitrack.theme.cover_generator]
- [ref:track.theme.cover_generator]

## universal.theme.dark @setting @universal

Universally declares the following settings:
- [ref:artist.theme.dark]
- [ref:catalog.theme.dark]
- [ref:multitrack.theme.dark]
- [ref:track.theme.dark]

## universal.theme.font @setting @universal

Universally declares the following settings:
- [ref:artist.theme.font]
- [ref:catalog.theme.font]
- [ref:multitrack.theme.font]
- [ref:track.theme.font]

## universal.theme.light @setting @universal

Universally declares the following settings:
- [ref:artist.theme.light]
- [ref:catalog.theme.light]
- [ref:multitrack.theme.light]
- [ref:track.theme.light]

## universal.theme.mode @setting @universal

Universally declares the following settings:
- [ref:artist.theme.mode]
- [ref:catalog.theme.mode]
- [ref:multitrack.theme.mode]
- [ref:track.theme.mode]

## universal.theme.round_corners @setting @universal

Universally declares the following settings:
- [ref:artist.theme.round_corners]
- [ref:catalog.theme.round_corners]
- [ref:multitrack.theme.round_corners]
- [ref:track.theme.round_corners]

## universal.theme.waveforms @setting @universal

Universally declares the following settings:
- [ref:artist.theme.waveforms]
- [ref:catalog.theme.waveforms]
- [ref:multitrack.theme.waveforms]
- [ref:track.theme.waveforms]

## universal.unlock_info @setting @universal

Universally declares the following settings:
- [ref:multitrack.unlock_info]
- [ref:track.unlock_info]
