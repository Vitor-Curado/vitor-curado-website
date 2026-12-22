# ---------- Frontend stage ---------
FROM node:22-bookworm-slim AS frontend

WORKDIR /app/client

COPY client/package.json client/package-lock.json ./
RUN npm ci

COPY client/ ./
RUN npm run build

# ---------- Planner stage ----------
FROM rust:latest AS planner
WORKDIR /app

RUN cargo install cargo-chef

COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ---------- Builder stage ----------
FROM rust:latest AS builder
WORKDIR /app

ENV SQLX_OFFLINE=true
ENV CARGO_BUILD_JOBS=1

RUN cargo install cargo-chef

COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

COPY . .

COPY --from=frontend /app/build/Vite ./build/Vite

RUN cargo run --release --bin assets
RUN cargo build --release

# ---------- Runtime stage ----------
FROM debian:bookworm-slim AS runtime

WORKDIR /app

# Spoon fed by GH Actions
ARG VERSION
ARG VCS_REF
ARG DESCRIPTION
ARG REPOSITORY

LABEL org.opencontainers.image.title="Vitor Curado's website" \
    org.opencontainers.image.description="${DESCRIPTION}" \
    org.opencontainers.image.version="${VERSION}" \
    org.opencontainers.image.revision="${VCS_REF}" \
    org.opencontainers.image.source="${REPOSITORY}"

COPY --from=builder /app/target/release/vitor-curado-website .
COPY --from=builder /app/build/Vite/.vite/manifest.json ./build/Vite/.vite/manifest.json

RUN useradd -m nonroot
USER nonroot:nonroot

EXPOSE 3000

CMD ["./vitor-curado-website"]
