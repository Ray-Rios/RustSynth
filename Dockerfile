# Multi-stage build for Rust audio synthesizer
FROM rust:latest as builder

# Install system dependencies for audio development and Windows cross-compilation
RUN apt-get update && apt-get install -y \
    pkg-config \
    libasound2-dev \
    libssl-dev \
    cmake \
    build-essential \
    gcc-mingw-w64-x86-64 \
    gcc-mingw-w64-i686 \
    wget \
    curl \
    git \
    && rm -rf /var/lib/apt/lists/*

# Add Windows target for cross-compilation
RUN rustup target add x86_64-pc-windows-gnu
RUN rustup target add i686-pc-windows-gnu

# Set up cargo config for cross-compilation
RUN mkdir -p /usr/local/cargo && \
    echo '[target.x86_64-pc-windows-gnu]' > /usr/local/cargo/config.toml && \
    echo 'linker = "x86_64-w64-mingw32-gcc"' >> /usr/local/cargo/config.toml && \
    echo 'ar = "x86_64-w64-mingw32-ar"' >> /usr/local/cargo/config.toml && \
    echo '' >> /usr/local/cargo/config.toml && \
    echo '[target.i686-pc-windows-gnu]' >> /usr/local/cargo/config.toml && \
    echo 'linker = "i686-w64-mingw32-gcc"' >> /usr/local/cargo/config.toml && \
    echo 'ar = "i686-w64-mingw32-ar"' >> /usr/local/cargo/config.toml

# Create app directory
WORKDIR /app

# Copy the source code
COPY . .

# Remove any existing lock file to allow fresh dependency resolution
RUN rm -f Cargo.lock

# Build for Windows target
RUN cargo build --release --target x86_64-pc-windows-gnu

# Development stage for hot reloading and development
FROM rust:latest as development

# Install same dependencies as builder
RUN apt-get update && apt-get install -y \
    pkg-config \
    libasound2-dev \
    libssl-dev \
    cmake \
    build-essential \
    gcc-mingw-w64-x86-64 \
    gcc-mingw-w64-i686 \
    wget \
    curl \
    git \
    vim \
    && rm -rf /var/lib/apt/lists/*

# Add Windows targets
RUN rustup target add x86_64-pc-windows-gnu
RUN rustup target add i686-pc-windows-gnu

# Install cargo-watch for hot reloading
RUN cargo install cargo-watch

# Set up cargo config
RUN mkdir -p /usr/local/cargo && \
    echo '[target.x86_64-pc-windows-gnu]' > /usr/local/cargo/config.toml && \
    echo 'linker = "x86_64-w64-mingw32-gcc"' >> /usr/local/cargo/config.toml && \
    echo 'ar = "x86_64-w64-mingw32-ar"' >> /usr/local/cargo/config.toml && \
    echo '' >> /usr/local/cargo/config.toml && \
    echo '[target.i686-pc-windows-gnu]' >> /usr/local/cargo/config.toml && \
    echo 'linker = "i686-w64-mingw32-gcc"' >> /usr/local/cargo/config.toml && \
    echo 'ar = "i686-w64-mingw32-ar"' >> /usr/local/cargo/config.toml

WORKDIR /app

# Keep container running for development
CMD ["tail", "-f", "/dev/null"]