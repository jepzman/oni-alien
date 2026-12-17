# syntax=docker/dockerfile:1
# Book 3, chapter 20 · the back office as a container image: the server and its site (the web app's WebAssembly,
# JavaScript and CSS) on a distroless base. Build it from the workspace, rust/, because the back office uses
# ../pos-core:
#
#   docker build -f crates/back-office/Dockerfile -t back-office .

# ANCHOR: chef
# The toolchain and the build tools, in a layer of their own: rebuilt only when this line changes.
ARG BUILDER=rust:1.97-slim-trixie
FROM ${BUILDER} AS chef
RUN cargo install --locked cargo-chef@0.1.78 cargo-leptos@0.3.13 \
 && rustup target add wasm32-unknown-unknown
WORKDIR /app
# ANCHOR_END: chef

# ANCHOR: planner
# A "recipe": just the workspace's manifests and lock file, so the next stage's dependency layer only changes
# when dependencies do.
FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json
# ANCHOR_END: planner

# ANCHOR: builder
FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Every dependency, built for both halves exactly as cargo-leptos will build them (chapter 11): the server with
# `ssr` in release, the browser's library with `hydrate` for wasm32 in the wasm-small profile. Hundreds of crates,
# cached until Cargo.lock changes.
RUN cargo chef cook --recipe-path recipe.json --release -p back-office \
        --no-default-features --features ssr \
 && cargo chef cook --recipe-path recipe.json --profile wasm-small -p back-office \
        --no-default-features --features hydrate --target wasm32-unknown-unknown
# Then the code itself: only this layer is rebuilt when a source file changes.
COPY . .
ENV SQLX_OFFLINE=true
# The commit, for /health's back-office-version header (chapter 24). Declared here, after the dependency layers,
# so a new commit only rebuilds this last step, which a code change rebuilds anyway.
ARG BACK_OFFICE_COMMIT=dev
ENV BACK_OFFICE_COMMIT=${BACK_OFFICE_COMMIT}
RUN cd crates/back-office && cargo leptos build --release
# ANCHOR_END: builder

# ANCHOR: runtime
# What runs: the binary, the site, glibc and CA certificates. No shell, no package manager, not root.
FROM gcr.io/distroless/cc-debian13:nonroot AS runtime
# The commit again, as a label a deploy can read without running the image (chapter 24).
ARG BACK_OFFICE_COMMIT=dev
LABEL org.opencontainers.image.revision=${BACK_OFFICE_COMMIT}
COPY --from=builder /app/target/release/back-office /usr/local/bin/back-office
COPY --from=builder /app/target/site /srv/back-office/site
ENV BACK_OFFICE_SITE=/srv/back-office/site \
    BACK_OFFICE_ADDR=0.0.0.0:3000 \
    LOG_FORMAT=json \
    RUST_LOG=info
EXPOSE 3000
ENTRYPOINT ["/usr/local/bin/back-office"]
# ANCHOR_END: runtime
