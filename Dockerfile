# syntax=docker/dockerfile:1

ARG RUST_VERSION=1.100
ARG NODE_VERSION=22

# ---------------------------------------------------------------------------
# Rust build: a single release binary with the migrations compiled in
# ---------------------------------------------------------------------------
FROM rust:${RUST_VERSION}-slim-bookworm AS server

WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo ./.cargo
COPY src ./src
COPY database ./database
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/build \
    cargo build --release --locked \
    && cp target/release/swanna-cms-api /usr/local/bin/app

# ---------------------------------------------------------------------------
# Frontend build (Vite)
# ---------------------------------------------------------------------------
FROM node:${NODE_VERSION}-alpine AS assets

WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --no-audit --no-fund

COPY vite.config.js tsconfig.json tailwind.config.js postcss.config.js ./
COPY resources ./resources
RUN npm run build

# ---------------------------------------------------------------------------
# Final image: the binary plus the directories it reads at runtime
# ---------------------------------------------------------------------------
FROM debian:bookworm-slim AS app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /var/www/html

COPY --from=server /usr/local/bin/app /usr/local/bin/app
COPY docker/entrypoint.sh /usr/local/bin/entrypoint
COPY public ./public
COPY resources/views ./resources/views
COPY --from=assets /app/public/build ./public/build

RUN mkdir -p storage/app/files storage/app/announcements storage/app/announcements_archive storage/logs \
    && chmod +x /usr/local/bin/entrypoint

ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=80 \
    CACHE_STORE=memory \
    QUEUE_CONNECTION=sync \
    SESSION_DRIVER=database

EXPOSE 80

HEALTHCHECK --interval=30s --timeout=5s --start-period=30s --retries=3 \
    CMD curl -fsS http://127.0.0.1/up >/dev/null || exit 1

ENTRYPOINT ["entrypoint"]
