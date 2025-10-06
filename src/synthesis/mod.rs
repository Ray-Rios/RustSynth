use std::collections::HashMap;

pub mod oscillator;
pub mod envelope;
pub mod filter;
pub mod voice;

pub use oscillator::*;
pub use envelope::*;
pub use filter::*;
pub use voice::*;

#[derive(Debug, Clone, Copy)]
pub struct AudioSample {
    pub left: f32,
    pub right: f32,
}

impl AudioSample {
    #[allow(dead_code)]
    pub fn new(left: f32, right: f32) -> Self {
        Self { left, right }
    }
    
    pub fn mono(value: f32) -> Self {
        Self { left: value, right: value }
    }
    
    pub fn silence() -> Self {
        Self { left: 0.0, right: 0.0 }
    }
}

impl std::ops::Add for AudioSample {
    type Output = Self;
    
    fn add(self, other: Self) -> Self {
        Self {
            left: self.left + other.left,
            right: self.right + other.right,
        }
    }
}

impl std::ops::Mul<f32> for AudioSample {
    type Output = Self;
    
    fn mul(self, scalar: f32) -> Self {
        Self {
            left: self.left * scalar,
            right: self.right * scalar,
        }
    }
}

pub struct SynthEngine {
    #[allow(dead_code)]
    sample_rate: f64,
    voices: Vec<Voice>,
    active_notes: HashMap<u8, usize>, // note -> voice index
    parameters: HashMap<String, f32>,
    master_volume: f32,
}

impl SynthEngine {
    pub fn new(sample_rate: f64) -> Self {
        let mut engine = Self {
            sample_rate,
            voices: Vec::new(),
            active_notes: HashMap::new(),
            parameters: HashMap::new(),
            master_volume: 0.7,
        };
        
        // Initialize polyphonic voices
        for _ in 0..16 {
            engine.voices.push(Voice::new(sample_rate));
        }
        
        // Initialize default parameters
        engine.init_default_parameters();
        
        engine
    }
    
    fn init_default_parameters(&mut self) {
        self.parameters.insert("master_volume".to_string(), 0.7);
        self.parameters.insert("osc1_wave".to_string(), 0.0); // Sine
        self.parameters.insert("osc1_freq_mult".to_string(), 1.0);
        self.parameters.insert("osc2_wave".to_string(), 1.0); // Sawtooth
        self.parameters.insert("osc2_freq_mult".to_string(), 1.0);
        self.parameters.insert("osc_mix".to_string(), 0.5);
        self.parameters.insert("filter_cutoff".to_string(), 0.8);
        self.parameters.insert("filter_resonance".to_string(), 0.1);
        self.parameters.insert("env_attack".to_string(), 0.01);
        self.parameters.insert("env_decay".to_string(), 0.1);
        self.parameters.insert("env_sustain".to_string(), 0.7);
        self.parameters.insert("env_release".to_string(), 0.3);
    }
    
    pub fn note_on(&mut self, note: u8, velocity: f32) {
        // Find an available voice
        if let Some(voice_index) = self.find_available_voice() {
            let frequency = Self::note_to_frequency(note);
            
            let voice = &mut self.voices[voice_index];
            voice.note_on(frequency, velocity, &self.parameters);
            
            self.active_notes.insert(note, voice_index);
        }
    }
    
    pub fn note_off(&mut self, note: u8) {
        if let Some(&voice_index) = self.active_notes.get(&note) {
            self.voices[voice_index].note_off();
            self.active_notes.remove(&note);
        }
    }

    #[allow(dead_code)]
    pub fn stop_all(&mut self) {
        for voice in &mut self.voices {
            voice.note_off();
        }
        self.active_notes.clear();
    }
    
    pub fn set_parameter(&mut self, param: &str, value: f32) {
        self.parameters.insert(param.to_string(), value);
        
        // Update master volume immediately
        if param == "master_volume" {
            self.master_volume = value;
        }
        
        // Update all active voices with new parameters
        for voice in &mut self.voices {
            if voice.is_active() {
                voice.update_parameters(&self.parameters);
            }
        }
    }
    
    pub fn process_sample(&mut self) -> AudioSample {
        let mut output = AudioSample::silence();
        
        // Sum all active voices
        for voice in &mut self.voices {
            if voice.is_active() {
                output = output + voice.process_sample();
            }
        }
        
        // Apply master volume
        output * self.master_volume
    }
    
    fn find_available_voice(&self) -> Option<usize> {
        // First, look for an inactive voice
        for (i, voice) in self.voices.iter().enumerate() {
            if !voice.is_active() {
                return Some(i);
            }
        }
        
        // If all voices are active, steal the oldest one
        // (This is a simple voice stealing algorithm)
        Some(0)
    }
    
    fn note_to_frequency(note: u8) -> f64 {
        // A4 = 440 Hz = MIDI note 69
        440.0 * 2.0_f64.powf((note as f64 - 69.0) / 12.0)
    }
    
    pub fn get_active_voice_count(&self) -> usize {
        self.voices.iter().filter(|v| v.is_active()).count()
    }
}