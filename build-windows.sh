#!/bin/bash

# Build script for creating Windows executable
echo "Building Rust Audio Synthesizer for Windows..."

# Create dist directory if it doesn't exist
mkdir -p dist

# Build using Docker
docker-compose up rust-synth-builder

# Check if build was successful
if [ -f "./dist/rust-audio-synth.exe" ]; then
    echo "✅ Build successful! Windows executable available at ./dist/rust-audio-synth.exe"
    echo "You can now copy this file to your Windows PC and run it."
else
    echo "❌ Build failed or no executable found."
    echo "Check the build logs above for errors."
fi