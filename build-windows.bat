@echo off
echo Building Rust Audio Synthesizer for Windows...

REM Create dist directory if it doesn't exist
if not exist "dist" mkdir dist

REM Build using Docker
docker-compose up rust-synth-builder

REM Check if build was successful
if exist "dist\rust-audio-synth.exe" (
    echo ✅ Build successful! Windows executable available at dist\rust-audio-synth.exe
    echo You can now run this file on your Windows PC.
) else (
    echo ❌ Build failed or no executable found.
    echo Check the build logs above for errors.
)

pause