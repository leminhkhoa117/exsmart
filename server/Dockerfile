# Build context la repo root.
# Stage client: build SPA thay vi dung vite dev server nhu truoc.
FROM node:22-alpine AS client-builder
WORKDIR /app
COPY client/package.json client/package-lock.json ./client/
RUN npm --prefix client ci
COPY shared ./shared
COPY client ./client
RUN npm --prefix client run build

FROM rust:1-slim AS builder
WORKDIR /build
COPY server ./server
COPY shared ./shared
COPY client/package.json ./client/package.json
WORKDIR /build/server
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/build/server/target cargo build --release -p pt-brain-server && cp /build/server/target/release/pt-brain-server /build/pt-brain-server

FROM debian:trixie-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 appuser
WORKDIR /app
COPY --from=builder /build/pt-brain-server /usr/local/bin/pt-brain-server
COPY --from=client-builder /app/client/dist /app/client/dist
# Production dung 1 container: API + SPA tinh (SERVE_CLIENT=true), khong can vite.
ENV SERVE_CLIENT=true CLIENT_DIST_DIR=/app/client/dist
# Disk uploads (STORAGE_DRIVER=disk) can ghi duoc bang appuser; production mac
# dinh dung GridFS (STORAGE_DRIVER=mongo) nhung dev/test co the bat disk.
RUN mkdir -p /app/uploads && chown -R appuser:appuser /app/uploads
USER appuser
EXPOSE 4000
HEALTHCHECK --interval=30s --timeout=5s --retries=3 --start-period=10s \
    CMD curl -fsS http://127.0.0.1:${PORT:-4000}/api/ready || exit 1
CMD ["pt-brain-server"]
