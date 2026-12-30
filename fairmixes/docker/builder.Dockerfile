# The `fairmixes-builder` image: our Faircamp CLI plus ffmpeg, nothing else. It parses media it
# did not write, so it runs with no network, a read-only root filesystem and one writable
# volume (see CLAUDE.md, "Security model"). Build from the repo root:
#
#   docker buildx build --platform linux/amd64 -f fairmixes/docker/builder.Dockerfile .
#
# amd64 only: Faircamp's own builds and our CI target amd64.
FROM rust:1.100.1-alpine3.25@sha256:2f8c15e04967a212aa08ed42123f793030e0db65b3d5da840b54cc48ef4bd51b AS build

RUN apk add --no-cache build-base cmake opus-dev
WORKDIR /src
COPY . .
# There is no .git here, so CI passes the commit for the version banner and generator tags.
ARG FAIRMIXES_REVISION=dev
# 1 makes the player's debug detail always on (CI sets it for tags containing "-debug").
ARG FAIRMIXES_DEBUG=0
RUN if [ "$FAIRMIXES_DEBUG" = 1 ]; then \
      sed -i 's/^const DEBUG_BUILD = false;/const DEBUG_BUILD = true;/' renderer/assets/player.js \
      && grep -q '^const DEBUG_BUILD = true;' renderer/assets/player.js; \
    fi
# `cargo install` names the binary after the crate; build-site.sh and the docs call it faircamp.
RUN cargo install --locked --path cli --features minify --root /opt/faircamp \
 && mv /opt/faircamp/bin/faircamp-cli /opt/faircamp/bin/faircamp

# Rust unit tests, not part of the shipped image: `docker build --target test .` (CI does).
FROM build AS test
RUN cargo test --locked -p faircamp-core -p faircamp-translations -p faircamp-renderer

FROM alpine:3.25.0@sha256:69447917796609cfd4bc55d0e4989e311549510ca3c5ee4eb768e25dce5f78bc

RUN apk add --no-cache ffmpeg opus

COPY --from=build /opt/faircamp/bin/faircamp /usr/local/bin/faircamp
COPY fairmixes/builder/build-site.sh /scripts/build-site.sh

LABEL org.opencontainers.image.title="fairmixes-builder" \
      org.opencontainers.image.description="Builds a static DJ-mix site with fairmixes, a fork of Faircamp (https://codeberg.org/simonrepp/faircamp) by Simon Repp and contributors" \
      org.opencontainers.image.source="https://github.com/djryanj/fairmixes" \
      org.opencontainers.image.licenses="AGPL-3.0-or-later"

# Same uid as the web pod, so one chown on the shared volume covers both. HOME must be writable and the
# pod's root filesystem is read-only, so it points at the /tmp volume.
USER 101:101
ENV HOME=/tmp
ENTRYPOINT ["/bin/sh", "/scripts/build-site.sh"]
