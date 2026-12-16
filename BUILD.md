<!--
    SPDX-FileCopyrightText: 2023-2026 Simon Repp
    SPDX-License-Identifier: CC0-1.0
-->

# Building from source

> These are **Faircamp's** build instructions and they work for this fork's code too (the CLI
> edition needs `cmake`, `ffmpeg` and `libopus`). fairmixes also builds as two container
> images: see [`fairmixes/docker/`](fairmixes/docker/) and the README.

There are two steps:

1. Install build/runtime dependencies (usually a single command, different on each system)
2. Check out the repository and invoke the build/install command (always the same)

For building the [docs](https://faircamp.org/docs) or internal
code documentation, see the sections at the end of the document.

## 1. Install build/runtime dependencies

Here you'll find simple, copy/pasteable install commands for almost all
commonly used systems. For those not documented see the general instructions
at the end of this section – and feel free to report your findings through a
Pull Request or via email/direct message.

### Linux

#### Alpine Linux

> Alpine Linux has not been tested, but technically should work,
> please report if there are any issues.

```bash
doas apk add alpine-sdk rsync rust cargo ffmpeg opus-dev
```

(If you manually installed rust via [rustup](https://rustup.rs/), remove `rust` from the command)

#### Arch Linux, Manjaro

```bash
sudo pacman -S cmake gcc git ffmpeg opus rsync rust
```

(If you manually installed rust via [rustup](https://rustup.rs/), remove `rust` from the command)

#### Debian, elementary OS, Linux Mint, Ubuntu

Install rust through the official [rustup](https://rustup.rs/) installer,
then install all required dependencies through the package manager:

```bash
# CLI edition
sudo apt install cmake ffmpeg gcc git libopus-dev rsync

# Desktop edition
sudo apt install build-essential cmake ffmpeg gcc git libfontconfig-dev libopus-dev pkg-config rsync
```

#### Fedora, CentOS, RHEL

> CentOS and RHEL have not been tested, but technically should work
> the same as Fedora - please report if there are any issues.

```bash
# CLI edition
sudo dnf install cmake ffmpeg-free gcc git opus-devel rsync rust

# Desktop edition
sudo dnf install cmake ffmpeg-free fontconfig-devel gcc git opus-devel rsync rust
```

(If you manually installed rust via [rustup](https://rustup.rs/), remove `rust` from the command)

#### Void Linux

```bash
sudo xbps-install -S cmake gcc git ffmpeg opus rsync rust cargo
```

(If you manually installed rust via [rustup](https://rustup.rs/), remove `rust` from the command)

### macOS

First install Homebrew by following the instructions on https://brew.sh.

Now you can build and install faircamp with this single command:

```bash
brew install faircamp
```

### FreeBSD

Install the required dependencies via FreeBSD's default package manager (ffmpeg, rsync, rust).

### Other platforms

What you need to have installed to build and run faircamp:

- **Rust 1.92** (or any newer version)

  Install [rust](https://rust-lang.org) on your system following the official [installation instructions](https://www.rust-lang.org/tools/install).

- **ffmpeg** (any somewhat recent version should work)

  Install [ffmpeg](https://ffmpeg.org) on your system, see [this page](https://ffmpeg.org/download.html) for instructions for various platforms. 

- **libopus** (often already provided by ffmpeg)

  Install [libopus](https://opus-codec.org/), e.g. from [this page](https://opus-codec.org/downloads/).

- **rsync**

  Install [rsync](https://rsync.samba.org/) on your system, e.g. from [this page](https://rsync.samba.org/download.html). 

It would be much appreciated if you submit your findings to this document so
it can help others. Also, likewise, if you run into issues it would be great
if you provide a report about it in the [issue tracker]
(https://codeberg.org/simonrepp/faircamp/issues). Thank you!

## 2. Run the compilation/installation command

First check out and enter the repository:

```bash
git clone https://codeberg.org/simonrepp/faircamp.git
cd faircamp
```

If you want to compile a **stable version** of Faircamp (for instance 2.0), check
out the respective tag before proceeding. For instance:

```bash
git checkout 2.0.0
```

If you want to compile the **latest development version** (only recommended if
you want to do development on Faircamp) you can skip the `git checkout (...)` step.

Now run this command to build and install:

```bash
# CLI edition
cargo install --locked --path cli

# Desktop edition
cargo install --locked --path desktop
```

Alternatively, you can also just *build* or *run* the application from source,
the commands for this are:

```bash
# CLI edition
cargo build --package faircamp-cli
cargo run --bin faircamp-cli -- [ARGUMENTS]

# Desktop edition
cargo build
cargo run -- [ARGUMENTS]
```

For more information regarding rust's build system consult the
[Cargo Book](https://doc.rust-lang.org/cargo/commands/cargo-doc.html).

### Uninstalling

If you want to uninstall faircamp at any point, run:

```bash
cargo uninstall faircamp
```

## Additional build options

### Bundled ffmpeg

By default, Faircamp only uses the system ffmpeg installation, i.e. ffmpeg
must be installed and available in one of the directories in the system's
`PATH` environment variable.

For distribution of Faircamp on (e.g.) Windows and macOS it is usually easier
to bundle ffmpeg with a release rather than ensuring its installation at the
system level. To facilitate this, two different build options exist:

- Use `cargo [build|install|run] --features use-bundled-ffmpeg ...` to
  produce a `faircamp` binary that will preferably use an `ffmpeg` binary
  placed right next to it in the same folder, but will otherwise try to
  locate and use a system-wide install of `ffmpeg`.

- Use `cargo [build|install|run] --features force-bundled-ffmpeg ...` to to
  produce a `faircamp` binary that will only use an `ffmpeg` binary placed
  right next to it in the same folder, and will never try to locate and use
  any other `ffmpeg` installed on the system.

Recap: Without either of these options, only the system `ffmpeg` is used.

### Custom splash image

You can customize the splash image that is displayed in the graphical desktop
application laucher and about screen. For this enable the `splash-image`
feature and set the environment variable `FAIRCAMP_SPLASH_IMAGE` to an
absolute path pointing to the image (`.png` recommended but other formats
should work as well):

```
FAIRCAMP_SPLASH_IMAGE=/path/to/image.png cargo build --features splash-image
```

Recommended image dimensions are between 800×320 and 1600×640. The aspect
ratio should be 2.5, otherwise the image is clipped to cover an area with
that aspect ratio.

### Minified assets

During building you can enable an optional feature that minifies all used CSS
and JS assets at build time.

**Note that this is considered experimental.** While there seem to be no
criticial issues with it (many production site have been running for months
with it enabled without any issues being reported) there was at least one
smaller unresolved glitch observed (a `backdrop-filter` property having
been removed during minification) which is yet to be investigated.

```
cargo build --features minify
```

### Version override

All main build targets (desktop application, command line interface, docs) can
be built with a version override, which is primarily used to distribute
pre-release builds and documentation for testing with a temporary updated
version such as `3.0~pre1`:

```
FAIRCAMP_VERSION=3.0~pre1 cargo build
```

## Building the docs

See the instructions in [`docs/README.md`](https://codeberg.org/simonrepp/faircamp/src/branch/main/docs/README.md).

## Building the internal code documentation

This will build and open docs for faircamp's codebase in your browser:

```
cargo doc --no-deps --open
```
