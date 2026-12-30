# ==============================================================================
# ECO Smart Farm System — Multi-stage Dockerfile (cargo-chef + Trunk)
# Targets:
#   - backend    : ECOFarm-Backend (Axum) + ECOFarm-Frontend (Leptos WASM dist/)
#                  + postgresql-client (pg_dump cho Encrypted Backup)
#   - ai-service : ECOFarm-AiService (Axum internal)
# ==============================================================================

# ------------------------------------------------------------------------------
# Stage 0: Base Chef Image
# ------------------------------------------------------------------------------
FROM lukemathwalker/cargo-chef:latest-rust-1-bookworm AS chef
WORKDIR /app
ENV SQLX_OFFLINE=true

# ------------------------------------------------------------------------------
# Stage 1: Compute Cargo Recipe (cache dependencies)
# ------------------------------------------------------------------------------
FROM chef AS planner
COPY Cargo.toml Cargo.lock ./
COPY ECOFarm-Shared ./ECOFarm-Shared
COPY ECOFarm-Database ./ECOFarm-Database
COPY ECOFarm-Iot ./ECOFarm-Iot
COPY ECOFarm-AiService ./ECOFarm-AiService
COPY ECOFarm-Backend ./ECOFarm-Backend
COPY ECOFarm-Frontend ./ECOFarm-Frontend
RUN cargo chef prepare --recipe-path recipe.json

# ------------------------------------------------------------------------------
# Stage 2: Build Native Rust Services (Backend + AI Service) với cargo-chef
# ------------------------------------------------------------------------------
FROM chef AS rust-builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json -p ecofarm-backend -p ecofarm-ai-service

COPY Cargo.toml Cargo.lock ./
COPY ECOFarm-Shared ./ECOFarm-Shared
COPY ECOFarm-Database ./ECOFarm-Database
COPY ECOFarm-Iot ./ECOFarm-Iot
COPY ECOFarm-AiService ./ECOFarm-AiService
COPY ECOFarm-Backend ./ECOFarm-Backend
COPY ECOFarm-Frontend ./ECOFarm-Frontend

RUN cargo build --release -p ecofarm-backend -p ecofarm-ai-service

# ------------------------------------------------------------------------------
# Stage 3: Build Frontend (Leptos CSR WASM via Trunk)
# ------------------------------------------------------------------------------
FROM chef AS frontend-builder

ARG TRUNK_VERSION=0.21.14
RUN rustup target add wasm32-unknown-unknown && \
    ARCH="$(uname -m)" && \
    case "$ARCH" in \
        x86_64)  TRUNK_ARCH="x86_64-unknown-linux-gnu" ;; \
        aarch64) TRUNK_ARCH="aarch64-unknown-linux-gnu" ;; \
        *) echo "Unsupported arch: $ARCH" && exit 1 ;; \
    esac && \
    curl -fsSL "https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-${TRUNK_ARCH}.tar.gz" \
        | tar -xz -C /usr/local/bin

COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --target wasm32-unknown-unknown --recipe-path recipe.json -p ecofarm-frontend

COPY Cargo.toml Cargo.lock ./
COPY ECOFarm-Shared ./ECOFarm-Shared
COPY ECOFarm-Database ./ECOFarm-Database
COPY ECOFarm-Iot ./ECOFarm-Iot
COPY ECOFarm-AiService ./ECOFarm-AiService
COPY ECOFarm-Backend ./ECOFarm-Backend
COPY ECOFarm-Frontend ./ECOFarm-Frontend

WORKDIR /app/ECOFarm-Frontend
RUN trunk build --release

# ------------------------------------------------------------------------------
# Stage 4: Runtime — Backend (serves Leptos WASM + REST + WebSocket + pg_dump)
# ------------------------------------------------------------------------------
FROM debian:bookworm-slim AS backend

RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates curl postgresql-client && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=rust-builder /app/target/release/ecofarm-backend /usr/local/bin/ecofarm-backend
COPY --from=frontend-builder /app/ECOFarm-Frontend/dist /app/dist

ENV PORT=8080
ENV STATIC_DIR=/app/dist
ENV RUST_LOG=info

EXPOSE 8080
CMD ["ecofarm-backend"]

# ------------------------------------------------------------------------------
# Stage 5: Runtime — AI Service (Internal Docker Network Only)
# ------------------------------------------------------------------------------
FROM debian:bookworm-slim AS ai-service

RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates curl && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=rust-builder /app/target/release/ecofarm-ai-service /usr/local/bin/ecofarm-ai-service

ENV PORT=8081
ENV RUST_LOG=info

EXPOSE 8081
CMD ["ecofarm-ai-service"]
