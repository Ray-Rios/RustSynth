use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub audio: AudioConfig,
    pub gui: GuiConfig,
    pub midi: MidiConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub sample_rate: u32,
    pub buffer_size: u32,
    pub channels: u16,
    pub bit_depth: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuiConfig {
    pub theme: String,
    pub window_size: (f32, f32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MidiConfig {
    pub input_device: Option<String>,
    pub output_device: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            audio: AudioConfig {
                sample_rate: 44100,  // Will be adjusted to device capabilities
                buffer_size: 512,    // Will use device default
                channels: 2,         // Will be adjusted to device capabilities  
                bit_depth: 16,
            },
            gui: GuiConfig {
                theme: "dark".to_string(),
                window_size: (1200.0, 800.0),
            },
            midi: MidiConfig {
                input_device: None,
                output_device: None,
            },
        }
    }
}

impl Config {
    pub fn load_or_default() -> Result<Self> {
        let config_path = Self::config_path();
        
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let config: Config = toml::from_str(&content)?;
            Ok(config)
        } else {
            let config = Config::default();
            config.save()?;
            Ok(config)
        }
    }
    
    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path();
        
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        
        let content = toml::to_string_pretty(self)?;
        std::fs::write(&config_path, content)?;
        Ok(())
    }
    
    fn config_path() -> PathBuf {
        if let Some(config_dir) = directories::ProjectDirs::from("com", "rustsynth", "RustAudioSynth") {
            config_dir.config_dir().join("config.toml")
        } else {
            PathBuf::from("config.toml")
        }
    }
}