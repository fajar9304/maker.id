# syntax=docker/dockerfile:1

FROM rust:1-slim-bookworm AS builder
WORKDIR /app

# Copy workspace manifests first for better Docker layer caching on Coolify
COPY Cargo.toml Cargo.lock ./
COPY crates/domain/Cargo.toml crates/domain/Cargo.toml
COPY crates/db/Cargo.toml crates/db/Cargo.toml
COPY crates/media-worker/Cargo.toml crates/media-worker/Cargo.toml
COPY crates/api/Cargo.toml crates/api/Cargo.toml

# Copy source code and build release binary
COPY crates crates
RUN cargo build --release --locked --bin maker-api

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home maker

COPY --from=builder /app/target/release/maker-api /usr/local/bin/maker-api

USER maker
ENV HOST=0.0.0.0
ENV PORT=8080
EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/health || exit 1

CMD ["/usr/local/bin/maker-api"]
