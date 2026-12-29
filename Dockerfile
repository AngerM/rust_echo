FROM lukemathwalker/cargo-chef:latest-rust-1 AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Build dependencies - this is the caching Docker layer!
RUN cargo chef cook --release --recipe-path recipe.json
# Build application
COPY . .
RUN cargo build --release --bin rust_echo

# We do not need the Rust toolchain to run the binary!
FROM debian:trixie-slim AS runtime
WORKDIR /app
ENV LOCO_ENV=production
COPY --from=builder /app/target/release/rust_echo /usr/local/bin/rust_echo
COPY --from=builder /app/config /app/config
ENTRYPOINT ["/usr/local/bin/rust_echo"]
CMD ["start"]
