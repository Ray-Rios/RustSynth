# Rust Audio Synthesizer

A professional-grade audio synthesizer and music production software built in Rust with cross-platform compatibility.

## Features

### 🎵 Advanced Synthesis Engine
- **Dual Oscillators**: Sine, Sawtooth, Square, Triangle, and Noise waveforms
- **ADSR Envelope Generator**: Precise amplitude control with attack, decay, sustain, and release
- **Low-pass Filter**: Resonant filter with cutoff and resonance controls
- **Polyphonic Playback**: Up to 16 simultaneous voices

### ✨ Professional Effects
- **Delay**: Configurable delay time, feedback, and wet/dry mix
- **Reverb**: Algorithmic reverb with room size and damping controls
- **Distortion**: Multiple distortion types (overdrive, fuzz, bitcrush, waveshaper)
- **Chorus**: Stereo chorus with rate, depth, and stereo width controls

### 🎼 DAW Capabilities
- **Multi-track Sequencer**: Record and playback MIDI sequences
- **Pattern-based Composition**: Create and arrange musical patterns
- **MIDI Support**: Full MIDI input/output with controller mapping
- **Real-time Recording**: Capture performances with quantization
- **Loop Support**: Seamless looping for composition workflows

### 🖥️ User Interface
- **Modern GUI**: Built with egui for cross-platform compatibility
- **Real-time Visualization**: Waveform and envelope displays
- **Virtual Keyboard**: On-screen MIDI keyboard for testing
- **Parameter Controls**: Intuitive sliders and controls for all parameters

## Development Environment

This project uses Docker for consistent development across platforms and cross-compilation to Windows.

### Prerequisites
- Docker and Docker Compose
- Git

### Quick Start

1. **Clone the repository**:
   ```bash
   git clone <your-repo-url>
   cd rust-audio-synth
   ```

2. **Start the development environment**:
   ```bash
   docker-compose up rust-synth-dev -d
   ```

3. **Enter the development container**:
   ```bash
   docker exec -it rust-synth-dev bash
   ```

4. **Build and run the project**:
   ```bash
   cargo run
   ```

### Building Windows Executable

To create a Windows `.exe` file:

**On Windows:**
```cmd
build-windows.bat
```

**On Unix systems:**
```bash
chmod +x build-windows.sh
./build-windows.sh
```

The Windows executable will be created in the `./dist/` directory.

### Development Workflow

1. **Hot Reload Development**:
   ```bash
   docker exec -it rust-synth-dev cargo watch -x run
   ```

2. **Testing**:
   ```bash
   docker exec -it rust-synth-dev cargo test
   ```

3. **Check Code Quality**:
   ```bash
   docker exec -it rust-synth-dev cargo clippy
   ```

## Project Structure

```
├── src/
│   ├── main.rs              # Application entry point
│   ├── audio.rs             # Audio engine and CPAL integration
│   ├── config.rs            # Configuration management
│   ├── gui.rs               # User interface with egui
│   ├── midi.rs              # MIDI input/output handling
│   ├── sequencer.rs         # DAW sequencing functionality
│   ├── synthesis/           # Synthesis components
│   │   ├── mod.rs           # Synthesis engine
│   │   ├── oscillator.rs    # Oscillator implementations
│   │   ├── envelope.rs      # Envelope generators
│   │   ├── filter.rs        # Digital filters
│   │   └── voice.rs         # Voice management
│   └── effects/             # Audio effects
│       ├── mod.rs           # Effect chain management
│       ├── delay.rs         # Delay effect
│       ├── reverb.rs        # Reverb effect
│       ├── distortion.rs    # Distortion effects
│       └── chorus.rs        # Chorus effect
├── Dockerfile               # Multi-stage Docker build
├── docker-compose.yml       # Development environment
├── build-windows.sh         # Unix build script
├── build-windows.bat        # Windows build script
└── Cargo.toml              # Rust dependencies and configuration
```

## Audio Architecture

### Signal Flow
```
MIDI Input → Voice Allocation → Oscillators → Filter → Envelope → Effects → Audio Output
```

### Key Components

- **AudioEngine**: Manages audio callbacks and communication with synthesis engine
- **SynthEngine**: Coordinates polyphonic voice rendering and parameter management
- **Voice**: Individual sound generators with oscillators, filter, and envelope
- **EffectChain**: Processes audio through configurable effect chains

## MIDI Mapping

| MIDI Controller | Parameter |
|----------------|-----------|
| CC 1 (Mod Wheel) | Filter Cutoff |
| CC 7 (Volume) | Master Volume |
| CC 71 | Filter Resonance |
| CC 73 | Envelope Attack |
| CC 74 | Filter Cutoff |
| CC 75 | Envelope Decay |

## Configuration

The application stores its configuration in:
- **Windows**: `%APPDATA%/RustAudioSynth/config.toml`
- **macOS**: `~/Library/Application Support/RustAudioSynth/config.toml`
- **Linux**: `~/.config/RustAudioSynth/config.toml`

### Sample Configuration
```toml
[audio]
sample_rate = 44100
buffer_size = 512
channels = 2
bit_depth = 16

[gui]
theme = "dark"
window_size = [1200.0, 800.0]

[midi]
input_device = "Your MIDI Controller"
output_device = "Your MIDI Output"
```

## Performance

### System Requirements
- **Minimum**: 2GB RAM, dual-core CPU
- **Recommended**: 4GB RAM, quad-core CPU
- **Audio Interface**: ASIO-compatible (Windows) or Core Audio (macOS)

### Optimization Features
- Lock-free audio processing
- Efficient voice allocation
- SIMD-optimized synthesis (where available)
- Configurable buffer sizes for latency optimization

## Contributing

1. Fork the repository
2. Create a feature branch
3. Implement your changes in the Docker development environment
4. Test thoroughly with `cargo test`
5. Run `cargo clippy` for code quality
6. Submit a pull request

## License

This project is licensed under the MIT License. See LICENSE file for details.

## Acknowledgments

- **CPAL**: Cross-platform audio library
- **egui**: Immediate mode GUI framework
- **midir**: Cross-platform MIDI I/O
- **Rust Audio Community**: For excellent audio processing libraries

## Roadmap

- [ ] Wavetable synthesis
- [ ] FM synthesis
- [ ] Advanced modulation (LFOs, envelopes)
- [ ] Audio file export (WAV, FLAC)
- [ ] Plugin support (VST3/AU)
- [ ] Advanced sequencer features
- [ ] Built-in drum machine
- [ ] Preset management system