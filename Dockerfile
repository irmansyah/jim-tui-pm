# Dockerfile — builds and packages the pm-backend binary.
# Build from the repo root: docker build -t pm-app-backend:latest .

########################
# Stage 1: build
########################
FROM rust:1.85-slim-bookworm AS builder

WORKDIR /app

# Install build deps SQLx/OpenSSL-adjacent crates commonly need.
# Trim this list if your Cargo.lock doesn't pull in openssl-sys.
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests first so dependency compilation is cached across builds
# that only change application code.
COPY Cargo.toml Cargo.lock ./
COPY crates/domain/Cargo.toml crates/domain/Cargo.toml
COPY crates/application/Cargo.toml crates/application/Cargo.toml
COPY crates/infrastructure/Cargo.toml crates/infrastructure/Cargo.toml
COPY crates/backend/Cargo.toml crates/backend/Cargo.toml
COPY crates/client/Cargo.toml crates/client/Cargo.toml
COPY crates/cli/Cargo.toml crates/cli/Cargo.toml
COPY crates/tui/Cargo.toml crates/tui/Cargo.toml

# Dummy source files so `cargo build` can resolve+cache dependencies
# without the real source (classic Docker-layer-caching trick for Rust).
RUN mkdir -p crates/domain/src crates/application/src crates/infrastructure/src \
    crates/backend/src crates/client/src crates/cli/src crates/tui/src \
    && echo "fn main() {}" > crates/backend/src/main.rs \
    && echo "fn main() {}" > crates/cli/src/main.rs \
    && echo "fn main() {}" > crates/tui/src/main.rs \
    && echo "" > crates/domain/src/lib.rs \
    && echo "" > crates/application/src/lib.rs \
    && echo "" > crates/infrastructure/src/lib.rs \
    && echo "" > crates/client/src/lib.rs

RUN cargo build --release -p backend || true

# Now copy the real source and build for real — only this layer
# re-runs when application code changes.
#
# IMPORTANT: `find ... -exec touch` (not just `touch main.rs`) is
# required here. Docker's COPY preserves each file's original mtime
# from the build context (your checkout), which is typically OLDER
# than the dummy-stub build above. Cargo decides whether to recompile
# a crate partly from source mtimes vs. its cached fingerprint — if we
# only touch backend/src/main.rs, Cargo sees the real domain/
# application/infrastructure/client source as "unchanged" (mtime not
# newer than the dummy build) and silently reuses the empty-stub
# .rlib artifacts for them, while only backend itself recompiles. That
# produces exactly the "could not find `http` in `infrastructure`" /
# "no `ProjectUseCases` in the root" style errors — backend compiles
# against real code, but links against the stale empty dependency
# crates. Touching every .rs file forces Cargo to treat the whole
# dependency chain as changed.
COPY crates ./crates
RUN find crates -name "*.rs" -exec touch {} \; \
    && cargo build --release -p backend

########################
# Stage 2: runtime
########################
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --shell /usr/sbin/nologin pmapp

WORKDIR /app

# Binary name: verify this matches your actual crates/backend/Cargo.toml
# [[bin]] name (README says "binary: pm-backend").
COPY --from=builder /app/target/release/pm-backend /usr/local/bin/pm-backend

# Migrations are applied by pm-backend itself on startup (per README),
# so they need to ship in the image alongside the binary.
COPY crates/backend/migrations ./migrations

USER pmapp
EXPOSE 8080

# DATABASE_URL, REDIS_URL, etc. are expected via environment / .env at
# runtime — see .env.example for the full list. Don't bake secrets into
# the image; pass them via `docker run -e` / compose / your orchestrator.
ENTRYPOINT ["/usr/local/bin/pm-backend"]
