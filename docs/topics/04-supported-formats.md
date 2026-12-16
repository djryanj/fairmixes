<!--
    SPDX-FileCopyrightText: 2023-2026 Simon Repp
    SPDX-License-Identifier: CC0-1.0
-->

# Supported Formats

This documents all audio and image formats that faircamp supports as **input**
files. In other words, these are the file formats you can put into your site
directory. This page does **not** document the formats that faircamp can
output - this is a different set of file formats, and documented in the
reference (see for instance [ref:multitrack.download_formats]).

## Supported audio formats

- aiff
- alac
- flac
- m4a (AAC or ALAC in an MP4 container; _fairmixes:_ not supported by Faircamp itself, and read through ffmpeg here)
- mp3
- ogg
- opus
- wav

_fairmixes:_ a raw `.aac` file (bare ADTS, no container) is **not** supported, because it has no
index to seek by. Wrap it without re-encoding: `ffmpeg -i in.aac -c copy out.m4a`. The AAC download
format is written as `.m4a` (AAC in an MP4 container, 256 kbit/s), not as raw `.aac`.

## Supported image formats

- gif
- jpg/jpeg
- png
- webp
