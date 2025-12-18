FROM lukemathwalker/cargo-chef:latest-rust-1.75 AS chef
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
RUN cargo build --release --bin serving

# We do not need the Rust toolchain to run the binary!
FROM gcr.io/distroless/cc-debian12 AS runtime
WORKDIR /app
COPY --from=builder /app/target/release/serving /usr/local/bin/serving
# Copy the model registry (in a real app this might be mounted or downloaded from S3)
# For this demo, we assume the model is available in the context or mounted
# COPY model_registry /app/model_registry 

ENV RUST_LOG=info
ENTRYPOINT ["/usr/local/bin/serving"]
