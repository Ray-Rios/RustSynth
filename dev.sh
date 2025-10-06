#!/bin/bash

# Development helper script
set -e

CONTAINER_NAME="rust-synth-dev"

case "$1" in
    "dev")
        echo "Starting development environment..."
        docker-compose up rust-synth-dev -d
        echo "Development container started. Use 'docker exec -it $CONTAINER_NAME bash' to enter."
        ;;
    "build")
        echo "Building Windows executable..."
        ./build-windows.sh
        ;;
    "run")
        echo "Running application in development container..."
        docker exec -it $CONTAINER_NAME cargo run
        ;;
    "test")
        echo "Running tests..."
        docker exec -it $CONTAINER_NAME cargo test
        ;;
    "check")
        echo "Running cargo check..."
        docker exec -it $CONTAINER_NAME cargo check
        ;;
    "clippy")
        echo "Running clippy..."
        docker exec -it $CONTAINER_NAME cargo clippy
        ;;
    "watch")
        echo "Starting development with hot reload..."
        docker exec -it $CONTAINER_NAME cargo watch -x run
        ;;
    "shell")
        echo "Opening shell in development container..."
        docker exec -it $CONTAINER_NAME bash
        ;;
    "stop")
        echo "Stopping development environment..."
        docker-compose down
        ;;
    "clean")
        echo "Cleaning build artifacts..."
        docker exec -it $CONTAINER_NAME cargo clean
        rm -rf dist/
        ;;
    *)
        echo "Rust Audio Synthesizer Development Helper"
        echo ""
        echo "Usage: $0 {command}"
        echo ""
        echo "Commands:"
        echo "  dev     - Start development environment"
        echo "  build   - Build Windows executable"
        echo "  run     - Run application in development container"
        echo "  test    - Run tests"
        echo "  check   - Run cargo check"
        echo "  clippy  - Run clippy linting"
        echo "  watch   - Start development with hot reload"
        echo "  shell   - Open shell in development container"
        echo "  stop    - Stop development environment"
        echo "  clean   - Clean build artifacts"
        echo ""
        exit 1
        ;;
esac