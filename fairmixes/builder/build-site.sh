#!/bin/sh
# Build the Faircamp site from the catalog in $SITE_DIR into $OUT_DIR.
#
#   $SITE_DIR  the catalog (music, and optionally manifests). Mounted READ-ONLY; never written.
#   $OUT_DIR   the only writable path: build (a symlink to the published site, switched atomically), site-* (the
#              current and the previous version), cache/ (Faircamp's cache)
#              and stage/ (a mirror of the catalog, described below).
#
# Faircamp wants every release in its own folder, plus a site.eno and a catalog page. To make
# "drop an mp3 in the folder" enough, this script keeps a staging mirror of the catalog and
# builds from that:
#   - a folder in the catalog is mirrored as it is (so its own manifests and cover art apply);
#   - an audio file loose in the catalog root is placed in a folder of its own, named after
#     the file, with a track.eno whose permalink comes from that name (so two mixes tagged
#     with the same title cannot collide, which Faircamp treats as a fatal error), and a picture
#     embedded in its tags becomes the folder's cover.jpg/cover.png (Faircamp ignores tags);
#   - other files in the root (a site.eno of your own, images) are mirrored as they are;
#   - if there is no site.eno, one is generated from the variables below; if there is no
#     catalog page, a homepage one is generated. Anything you provide wins.
# Files are hard-linked into the mirror when the filesystem allows it, otherwise copied; a file
# whose size and modification time already match is left alone, so only new or changed files
# cost anything. Files removed from the catalog are removed from the mirror. Unchanged sources
# make the build itself a near no-op (Faircamp's cache is keyed on content).
#
# Why a mirror and not symlinks: Faircamp ignores symlinks (tested: it builds, with 0 tracks).
# Why not build in the catalog: Faircamp can delete and recreate its cache directory, which
# needs write access to that directory's parent, and the catalog is read-only on purpose.
#
#   SITE_TITLE         default "DJ Mixes"
#   BASE_URL           e.g. https://mixes.example.com/  (RSS feed and absolute links)
#   DOWNLOAD_FORMATS   space separated, default "mp3 original"; empty turns downloads off.
#                      Valid: aac aiff alac flac mp3 ogg_vorbis opus_48 opus_96 opus_128 original wav
set -eu

SITE="${SITE_DIR:-/catalog}"
OUT="${OUT_DIR:-/out}"
STAGE="$OUT/stage"
TITLE="${SITE_TITLE:-DJ Mixes}"
BASE_URL="${BASE_URL:-}"
FORMATS="${DOWNLOAD_FORMATS-mp3 original}"
KEEP="$(mktemp)"                       # names that belong in the top level of the mirror
trap 'rm -f "$KEEP"' EXIT

if [ ! -d "$SITE" ] || [ ! -r "$SITE" ]; then
  echo "ERROR: catalog $SITE is missing or unreadable by uid $(id -u)." >&2
  exit 1
fi
if [ ! -d "$OUT" ] || [ ! -w "$OUT" ]; then
  echo "ERROR: output directory $OUT must exist and be writable by uid $(id -u). Create the" >&2
  echo "output folder (for example .faircamp_site inside the catalog volume) and chown it to" >&2
  echo "that uid." >&2
  exit 1
fi
mkdir -p "$STAGE"

# "Mix Name (2026).mp3" -> "mix-name-2026"
slug() { printf '%s' "$1" | tr 'A-Z' 'a-z' | sed 's/[^a-z0-9][^a-z0-9]*/-/g; s/^-//; s/-$//'; }

# put_file SRC DST: hard link, else copy (keeping the modification time), skipping a file that
# is already there with the same size and modification time.
put_file() {
  if [ -f "$2" ] && [ "$(stat -c '%s %Y' "$1")" = "$(stat -c '%s %Y' "$2")" ]; then return 0; fi
  rm -f "$2"
  ln "$1" "$2" 2>/dev/null || cp -p "$1" "$2"
}

# extract_cover SRC DIR: put the first picture embedded in audio file SRC into DIR as cover.jpg or
# cover.png, where Faircamp picks it up (it ignores pictures in tags). JPEG and PNG are copied as
# they are, anything else is re-encoded as JPEG. Cached by the source's modification time, and a
# source without a picture removes a stale cover. Never fatal: the mix publishes with a generated cover.
extract_cover() {
  for c in "$2/cover.jpg" "$2/cover.png"; do
    if [ -f "$c" ] && [ "$(stat -c '%Y' "$1")" = "$(stat -c '%Y' "$c")" ]; then return 0; fi
  done
  rm -f "$2/cover.jpg" "$2/cover.png"
  codec=$(ffprobe -v error -protocol_whitelist file,pipe -select_streams v:0 -show_entries stream=codec_name -of csv=p=0 "$1" 2>/dev/null | head -n 1) || codec=""
  case "$codec" in
    "")    return 0 ;;
    mjpeg) ext=jpg; vopt="copy" ;;
    png)   ext=png; vopt="copy" ;;
    *)     ext=jpg; vopt="mjpeg" ;;
  esac
  tmp="$2/.cover.part.$ext"
  rm -f "$tmp"
  echo "extracting the cover from $(basename "$1")"
  if ffmpeg -nostdin -hide_banner -loglevel error -protocol_whitelist file,pipe -i "$1" -an -map 0:v:0 -frames:v 1 -c:v "$vopt" -f image2 "$tmp"; then
    mv "$tmp" "$2/cover.$ext" && touch -r "$1" "$2/cover.$ext"
  else
    echo "WARNING: could not extract the cover from $1; using a generated one" >&2
    rm -f "$tmp"
  fi
}

# sync_tree SRC_DIR DST_DIR: mirror a directory, then drop what no longer exists in SRC_DIR.
sync_tree() {
  mkdir -p "$2"
  (cd "$1" && find . -type d) | while IFS= read -r d; do mkdir -p "$2/$d"; done
  (cd "$1" && find . -type f) | while IFS= read -r f; do put_file "$1/$f" "$2/$f"; done
  (cd "$2" && find . -type f) | while IFS= read -r f; do [ -e "$1/$f" ] || rm -f "$2/$f"; done
  find "$2" -mindepth 1 -type d -empty -delete
}

for p in "$SITE"/*; do
  [ -e "$p" ] || continue            # an empty catalog leaves the glob unexpanded
  name=$(basename "$p")
  if [ -d "$p" ]; then
    printf '%s\n' "$name" >> "$KEEP"
    sync_tree "$p" "$STAGE/$name"
    continue
  fi
  lower=$(printf '%s' "$name" | tr 'A-Z' 'a-z')
  case "$lower" in
    *.aac)
      # Faircamp ignores these without a word and publishes a release with no tracks, which is
      # worse than failing: raw ADTS has no index to seek by, so it is not accepted at all.
      echo "ERROR: $name is a raw .aac (ADTS) file, which is not supported. Wrap it as .m4a without" >&2
      echo "re-encoding: ffmpeg -i \"$name\" -c copy \"${name%.*}.m4a\"" >&2
      exit 1
      ;;
    *.mp3|*.flac|*.wav|*.ogg|*.oga|*.opus|*.m4a|*.aif|*.aiff)
      base="${name%.*}"
      printf '%s\n' "$base" >> "$KEEP"
      mkdir -p "$STAGE/$base"
      # Only this one audio file belongs in the folder (plus the generated track.eno and cover).
      for old in "$STAGE/$base"/*; do
        o=$(basename "$old")
        [ -e "$old" ] && [ "$o" != "$name" ] && [ "$o" != "track.eno" ] && [ "$o" != "cover.jpg" ] && [ "$o" != "cover.png" ] && rm -rf "$old"
      done
      put_file "$p" "$STAGE/$base/$name"
      extract_cover "$p" "$STAGE/$base"
      printf 'permalink: %s\n' "$(slug "$base")" > "$STAGE/$base/track.eno"
      ;;
    *)
      printf '%s\n' "$name" >> "$KEEP"
      put_file "$p" "$STAGE/$name"
      ;;
  esac
done

# Remove what is gone from the catalog (the generated defaults too: they are rewritten below).
for e in "$STAGE"/* "$STAGE"/.[!.]*; do
  [ -e "$e" ] || continue
  n=$(basename "$e")
  grep -qxF -- "$n" "$KEEP" || rm -rf "$e"
done

# Defaults, unless the catalog supplies its own (those were mirrored above and win).
if ! grep -qxF 'site.eno' "$KEEP"; then
  {
    printf 'title: %s\n' "$TITLE"
    [ -n "$BASE_URL" ] && printf 'base_url: %s\n' "$BASE_URL"
    if [ -n "$FORMATS" ]; then
      printf '\ntrack.download_formats:\n'
      for f in $FORMATS; do printf -- '- %s\n' "$f"; done
    fi
  } > "$STAGE/site.eno"
fi
if [ -z "$(find "$STAGE" -maxdepth 2 -name catalog.eno -print -quit)" ]; then
  mkdir -p "$STAGE/Homepage"
  printf 'title: %s\npermalink: homepage\n' "$TITLE" > "$STAGE/Homepage/catalog.eno"
fi

faircamp --version

# Faircamp empties its build directory before it writes, so building into the published one would
# take every page (and every stream in flight) away for the length of the build. Each build goes
# into its own directory, and "build" (what the web server serves) is a symlink that is switched
# to it with one rename, so there is no moment without a site. The previous version is kept until
# the next run, so a listener whose stream began before the switch can finish it. A failed build
# never reaches the switch: the published site stays as it was and this exits non-zero (the Job
# shows as failed).
# --non-interactive: the first run would otherwise stop to ask for confirmation, and there is
# no terminal.
rm -rf "$OUT/build.link"
GENERATION="$(basename "$(mktemp -d "$OUT/site-XXXXXX")")"
chmod 755 "$OUT/$GENERATION"

faircamp build --non-interactive --site-dir "$STAGE" --build-dir "$OUT/$GENERATION" --cache-dir "$OUT/cache"

# A site published by an earlier version of this script is a real directory called "build".
if [ -d "$OUT/build" ] && [ ! -L "$OUT/build" ]; then
  mv "$OUT/build" "$OUT/site-0"
  ln -s site-0 "$OUT/build"
fi

PREVIOUS="$(readlink "$OUT/build" 2>/dev/null || true)"
ln -s "$GENERATION" "$OUT/build.link"
mv -T "$OUT/build.link" "$OUT/build"

for generation in "$OUT"/site-*; do
  name="${generation##*/}"
  if [ "$name" != "$GENERATION" ] && [ "$name" != "$PREVIOUS" ]; then rm -rf "$generation"; fi
done
