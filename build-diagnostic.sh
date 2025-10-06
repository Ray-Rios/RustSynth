#!/bin/bash

echo "Building Rust Audio Synthesizer Diagnostic for Windows..."

# Build the diagnostic version specifically
docker-compose up --build diagnostic-builder

echo "✅ Diagnostic build complete! Executable available at ./dist/diagnostic.exe"
echo "This version will show detailed debug output to help identify the crash cause."