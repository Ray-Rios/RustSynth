use cpal::{Stream, StreamConfig, SampleRate, BufferSize};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crossbeam::channel::{Receiver, Sender, unbounded};
use parking_lot::RwLock;
use std::sync::Arc;
use anyhow::Result;

use crate::config::Config;
use crate::synthesis::SynthEngine;

pub struct AudioEngine {
    _stream: Stream,
    sample_rate: u32,
    synth_engine: Arc<RwLock<SynthEngine>>,
    command_sender: Sender<AudioCommand>,
}

#[derive(Debug, Clone)]
pub enum AudioCommand {
    NoteOn { note: u8, velocity: f32 },
    NoteOff { note: u8 },
    SetParameter { param: String, value: f32 },
}

impl AudioEngine {
    pub fn new(config: &Config) -> Result<Self> {
        log::info!("Initializing audio engine...");
        
        let host = cpal::default_host();
        log::info!("Audio host: {:?}", host.id());
        
        let device = host.default_output_device()
            .ok_or_else(|| anyhow::anyhow!("No audio output device available. Please check your audio drivers and ensure an audio device is connected."))?;
        
        log::info!("Using audio device: {:?}", device.name());
        
        let sample_rate = config.audio.sample_rate;
        let channels = config.audio.channels;
        let buffer_size = config.audio.buffer_size;
        
        log::info!("Audio config - Sample rate: {}, Channels: {}, Buffer size: {}", sample_rate, channels, buffer_size);
        
        let supported_configs: Vec<_> = device.supported_output_configs()
            .map_err(|e| anyhow::anyhow!("Failed to get supported audio configs: {}", e))?
            .collect();
        
        log::info!("Device supports {} audio configurations", supported_configs.len());
        
        // Log all supported configurations for debugging
        for (i, config) in supported_configs.iter().enumerate() {
            log::info!("Config {}: {:?}", i, config);
        }
        
        // Find the best supported configuration
        let best_config = supported_configs.iter()
            .find(|config| {
                config.channels() <= 2 && 
                config.min_sample_rate().0 <= sample_rate && 
                config.max_sample_rate().0 >= sample_rate
            })
            .or_else(|| supported_configs.first())
            .ok_or_else(|| anyhow::anyhow!("No compatible audio configuration found"))?;
        
        log::info!("Selected config: {:?}", best_config);
        
        // Use the device's preferred configuration with our sample rate if possible
        let actual_sample_rate = if best_config.min_sample_rate().0 <= sample_rate && 
                                     best_config.max_sample_rate().0 >= sample_rate {
            sample_rate
        } else {
            best_config.max_sample_rate().0
        };
        
        let actual_channels = std::cmp::min(channels, best_config.channels());
        
        log::info!("Adjusted audio config - Sample rate: {}, Channels: {}", actual_sample_rate, actual_channels);
        
        let stream_config = StreamConfig {
            channels: actual_channels.into(),
            sample_rate: SampleRate(actual_sample_rate),
            buffer_size: BufferSize::Default, // Use device default instead of fixed size
        };
        
        log::info!("Attempting to create audio stream...");
        
        let synth_engine = Arc::new(RwLock::new(SynthEngine::new(actual_sample_rate as f64)));
        let synth_engine_clone = Arc::clone(&synth_engine);
        
        let (command_sender, command_receiver): (Sender<AudioCommand>, Receiver<AudioCommand>) = unbounded();
        
        let stream = device.build_output_stream(
            &stream_config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                Self::audio_callback(data, &synth_engine_clone, &command_receiver, actual_channels);
            },
            |err| {
                log::error!("Audio stream error: {}", err);
            },
            None,
        ).map_err(|e| anyhow::anyhow!("Failed to build audio output stream: {}. This might be due to incompatible audio settings or driver issues.", e))?;
        
        log::info!("Audio stream created successfully, starting playback...");
        
        stream.play()
            .map_err(|e| anyhow::anyhow!("Failed to start audio stream playback: {}", e))?;
        
        log::info!("Audio engine initialized successfully");
        
        Ok(AudioEngine {
            _stream: stream,
            sample_rate: actual_sample_rate,
            synth_engine,
            command_sender,
        })
    }
    
    fn audio_callback(
        output: &mut [f32],
        synth_engine: &Arc<RwLock<SynthEngine>>,
        command_receiver: &Receiver<AudioCommand>,
        channels: u16,
    ) {
        // Process any pending commands
        while let Ok(command) = command_receiver.try_recv() {
            let mut engine = synth_engine.write();
            match command {
                AudioCommand::NoteOn { note, velocity } => {
                    engine.note_on(note, velocity);
                }
                AudioCommand::NoteOff { note } => {
                    engine.note_off(note);
                }
                AudioCommand::SetParameter { param, value } => {
                    engine.set_parameter(&param, value);
                }
            }
        }
        
        // Generate audio samples
        let mut engine = synth_engine.write();
        let frames = output.len() / channels as usize;
        
        for frame in 0..frames {
            let sample = engine.process_sample();
            
            // Write to all channels (mono to stereo conversion)
            for channel in 0..channels as usize {
                let index = frame * channels as usize + channel;
                if index < output.len() {
                    output[index] = match channel {
                        0 => sample.left,  // Left channel
                        1 => sample.right, // Right channel
                        _ => (sample.left + sample.right) * 0.5, // Additional channels get mixed
                    };
                }
            }
        }
    }
    
    pub fn send_command(&self, command: AudioCommand) -> Result<()> {
        self.command_sender.send(command)
            .map_err(|_| anyhow::anyhow!("Failed to send audio command"))?;
        Ok(())
    }
    
    pub fn note_on(&self, note: u8, velocity: f32) -> Result<()> {
        self.send_command(AudioCommand::NoteOn { note, velocity })
    }
    
    pub fn note_off(&self, note: u8) -> Result<()> {
        self.send_command(AudioCommand::NoteOff { note })
    }
    
    pub fn set_parameter(&self, param: &str, value: f32) -> Result<()> {
        self.send_command(AudioCommand::SetParameter { 
            param: param.to_string(), 
            value 
        })
    }
    
    pub fn get_synth_engine(&self) -> Arc<RwLock<SynthEngine>> {
        Arc::clone(&self.synth_engine)
    }
    
    pub fn get_sample_rate(&self) -> u32 {
        self.sample_rate
    }
}