# Multi-stage Docker build for Nextcloud PointCloud ExApp
# Simplified version for testing - skipping LAStools and PotreeConverter build

# Build stage
FROM rust:1.85-slim AS builder

# Install build dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Set working directory
WORKDIR /app

# Copy Rust application
COPY app/ex_app/backend/Cargo.toml /app/Cargo.toml
COPY app/ex_app/backend/src /app/src

# Build Rust application (optimized for production)
RUN cargo build --release && \
    cp /app/target/release/nc_potree /usr/local/bin/nc_potree && \
    rm -rf /app/target /app/.cargo

# Runtime stage - minimal image
FROM debian:bookworm-slim AS runtime

# Install runtime dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    wget \
    curl \
    tini \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy built binary
COPY --from=builder /usr/local/bin/nc_potree /usr/local/bin/nc_potree

# Create persistent storage directory
RUN mkdir -p /nc_app_nc_potree_data/pointclouds

# Set working directory
WORKDIR /app

# Set environment variables
ENV APP_HOST=0.0.0.0
ENV APP_PORT=2345
ENV RUST_LOG=nc_potree=info
ENV RUST_BACKTRACE=1

# Expose port
EXPOSE 2345

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
  CMD wget --no-verbose --tries=1 --spider http://localhost:2345/heartbeat || exit 1

# Use tini for proper signal handling
ENTRYPOINT ["/sbin/tini", "--"]
CMD ["/usr/local/bin/nc_potree"]
