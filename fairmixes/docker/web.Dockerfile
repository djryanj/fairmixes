# The `fairmixes-web` image: nginx serving the builder's output and nothing else. No ffmpeg, no
# Faircamp, no build tools; the site arrives as a read-only volume. Build from the repo root:
#
#   docker buildx build -f fairmixes/docker/web.Dockerfile .
FROM nginxinc/nginx-unprivileged:1.31.7-alpine@sha256:b5047b9b76845eac124358373c6852377c52e4b05834a47647e955dd91cb8f1e

LABEL org.opencontainers.image.title="fairmixes-web" \
      org.opencontainers.image.description="Serves the static site built by fairmixes-builder (a fork of Faircamp, https://codeberg.org/simonrepp/faircamp)" \
      org.opencontainers.image.source="https://github.com/djryanj/fairmixes"

COPY fairmixes/docker/security-headers.conf /etc/nginx/fairmixes-headers.conf
COPY fairmixes/docker/nginx.conf /etc/nginx/conf.d/default.conf
