<!--
    SPDX-FileCopyrightText: 2023-2026 Simon Repp
    SPDX-License-Identifier: CC0-1.0
-->

# Getting Started

## The site directory

Faircamp reads a directory on your disk, the *site directory*. Based on its
contents, it generates a website, which it writes to another directory,
the *build directory*.

Here is an example of a site directory:

```folder_example
The Artist/
   Greatest Hits/
      One Hit Wonder.mp3
      Summer Hit.mp3
      Underrated Cult Song.mp3
   Excellent Single/
      Excellent Single.mp3
   Bootlegs/
      Live in Megacity/
         Best Ballad Ever.mp3
         Another Summer Hit.mp3
         CD Sleeve.jpg
         Booklet.pdf
```

A site directory is just **nested subdirectories** that contain **audio
files, images and other files.**

## Preparing your site directory

Faircamp categorizes the subdirectories in your site directory based on two
simple rules:

1. Directories that contain **exactly one audio file** (think singles) become *track releases*
2. Directories that contain **multiple audio files** (think albums, podcasts, playlists) become *multitrack releases*

Applying these rules to the example site directory above:

```folder_example
The Artist/
   Greatest Hits/ -- <- Multitrack release (multiple audio files)
      One Hit Wonder.mp3
      Summer Hit.mp3
      Underrated Cult Song.mp3
   Excellent Single/ -- <- Track release (one audio file)
      Excellent Single.mp3
   Bootlegs/
      Live in Megacity/ -- <- Multitrack release (multiple audio files)
         Best Ballad Ever.mp3
         Another Summer Hit.mp3
         CD Sleeve.jpg
         Booklet.pdf
```

Knowing this and following the example above, you can now prepare your own
site directory, keeping one thing in mind:

The more releases you put in your site directory, the longer it takes faircamp
to generate your site, so for the learning experience it is actually
recommended to start with a smaller site (and later expand from that, you can
always add more content). Around 2-3 albums (if you produce music) or 2-3
longer episodes (if you produce a podcast) would be a good starting point.

## Building your site

If you haven't installed Faircamp yet, now is the time. You can get it in
the download section on the [website](https://faircamp.org).

Faircamp comes in two flavors – if you're unsure whether to use the desktop
application or the command line interface, go with the desktop
application.

With the installation complete, move on to the applicable paragraph below.

### Using the desktop application

Launch faircamp, then click `Open existing site` to locate and open your site
directory in the editor. As soon as the editor has loaded your site, click
`Build` and wait until the process is finished.

Recall that this process takes proportionally longer the more content you put
in your site directory, so if you feel you put way too many things into your
site directory and it takes too long, you can always cancel the build, remove
a few releases and reopen and/or rebuild the site for a smaller run.

When the build has finished, click `Preview` and your finished website will
open in your browser.

Congratulations, your faircamp site is now alive and kicking!

### Using the command line interface

Open the terminal and change (`cd`) into your site directory, then run
the following command:

```
faircamp --preview .
```

Faircamp will now read your site directory and generate a website from it,
writing all resulting files to a `.faircamp_build` folder inside the site
directory.

With `--preview` specified, it will automatically open the
generated website in your browser after building is complete (You can press
`Ctrl+C` in the terminal to kill the preview server again).

And that's it, your faircamp site is now alive and kicking.
