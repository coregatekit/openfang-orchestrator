# Builder stage
FROM rust:1.80-slim-bookworm AS builder

# Install build dependencies (e.g., pkg-config, libssl-dev for reqwest)
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

WORKDIR /usr/src/app

# Copy Cargo.toml and Cargo.lock first to cache dependencies
COPY Cargo.toml ./

# Create a dummy src/main.rs to build dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm src/main.rs

# Now copy the actual source code
COPY src ./src

# Touch main.rs to ensure it's recompiled, then build the real release
RUN touch src/main.rs
RUN cargo build --release

# Runner stage
FROM debian:bookworm-slim

# Install runtime dependencies (OpenSSL is needed for reqwest/https)
RUN apt-get update && apt-get install -y libssl3 ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the compiled binary from the builder stage
COPY --from=builder /usr/src/app/target/release/openfang-orchestrator /app/openfang-orchestrator

# Expose the Axum server port
EXPOSE 3000

# Run the binary
CMD ["/app/openfang-orchestrator"]
