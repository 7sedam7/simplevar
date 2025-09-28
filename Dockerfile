ARG PUBLIC_SERVICE_PORT=3000
ARG ADMIN_SERVICE_PORT=4000

FROM rust:1.90.0-slim AS builder

# Install system dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy manifests first for better layer caching
COPY Cargo.toml Cargo.lock ./

# Create dummy main.rs to build dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs

# Build dependencies (cached layer)
RUN cargo build --release && rm -rf src

# Copy source code
COPY src ./src

# Build the actual application
# Touch main.rs to ensure it's rebuilt
RUN touch src/main.rs && cargo build --release

# Runtime stage
FROM gcr.io/distroless/cc-debian12
WORKDIR /app

COPY --from=builder /app/target/release/simplevar ./app

EXPOSE ${PUBLIC_SERVICE_PORT}
EXPOSE ${ADMIN_SERVICE_PORT}

ENTRYPOINT ["./app"]
