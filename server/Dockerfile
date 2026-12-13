# Build context la repo root (giong server/Dockerfile cu).
FROM rust:1-slim AS builder
WORKDIR /build
COPY server ./server
COPY shared ./shared
COPY client/package.json ./client/package.json
WORKDIR /build/server
RUN cargo build --release -p pt-brain-server

FROM debian:trixie-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 appuser
WORKDIR /app
COPY --from=builder /build/server/target/release/pt-brain-server /usr/local/bin/pt-brain-server
USER appuser
EXPOSE 4000
HEALTHCHECK --interval=30s --timeout=5s --retries=3 --start-period=10s \
    CMD curl -fsS http://127.0.0.1:${PORT:-4000}/api/ready || exit 1
CMD ["pt-brain-server"]
