use std::collections::HashMap;
use crate::synthesis::{AudioSample, Oscillator, WaveformType, ADSREnvelope, BiquadFilter, FilterType};

pub struct Voice {
    sample_rate: f64,
    frequency: f64,
    velocity: f32,
    is_active: bool,
    
    // Oscillators
    osc1: Oscillator,
    osc2: Oscillator,
    
    // Envelope
    amp_envelope: ADSREnvelope,
    
    // Filter
    filter: BiquadFilter,
    
    // Voice parameters
    osc_mix: f64, // 0.0 = osc1 only, 1.0 = osc2 only
}

impl Voice {
    pub fn new(sample_rate: f64) -> Self {
        Self {
            sample_rate,
            frequency: 440.0,
            velocity: 0.0,
            is_active: false,
            osc1: Oscillator::new(sample_rate),
            osc2: Oscillator::new(sample_rate),
            amp_envelope: ADSREnvelope::new(sample_rate),
            filter: BiquadFilter::new(sample_rate, FilterType::LowPass),
            osc_mix: 0.5,
        }
    }
    
    pub fn note_on(&mut self, frequency: f64, velocity: f32, parameters: &HashMap<String, f32>) {
        self.frequency = frequency;
        self.velocity = velocity;
        self.is_active = true;
        
        // Set oscillator frequencies
        self.osc1.set_frequency(frequency);
        self.osc2.set_frequency(frequency);
        
        // Reset oscillator phases for consistent sound
        self.osc1.reset_phase();
        self.osc2.reset_phase();
        
        // Trigger envelope
        self.amp_envelope.note_on();
        
        // Update parameters
        self.update_parameters(parameters);
    }
    
    pub fn note_off(&mut self) {
        self.amp_envelope.note_off();
    }
    
    pub fn update_parameters(&mut self, parameters: &HashMap<String, f32>) {
        // Oscillator 1 parameters
        if let Some(&wave) = parameters.get("osc1_wave") {
            self.osc1.set_waveform(WaveformType::from(wave));
        }
        if let Some(&freq_mult) = parameters.get("osc1_freq_mult") {
            self.osc1.set_frequency_multiplier(freq_mult as f64);
        }
        
        // Oscillator 2 parameters
        if let Some(&wave) = parameters.get("osc2_wave") {
            self.osc2.set_waveform(WaveformType::from(wave));
        }
        if let Some(&freq_mult) = parameters.get("osc2_freq_mult") {
            self.osc2.set_frequency_multiplier(freq_mult as f64);
        }
        
        // Oscillator mix
        if let Some(&mix) = parameters.get("osc_mix") {
            self.osc_mix = mix as f64;
        }
        
        // Envelope parameters
        if let Some(&attack) = parameters.get("env_attack") {
            self.amp_envelope.set_attack(attack as f64);
        }
        if let Some(&decay) = parameters.get("env_decay") {
            self.amp_envelope.set_decay(decay as f64);
        }
        if let Some(&sustain) = parameters.get("env_sustain") {
            self.amp_envelope.set_sustain(sustain as f64);
        }
        if let Some(&release) = parameters.get("env_release") {
            self.amp_envelope.set_release(release as f64);
        }
        
        // Filter parameters
        if let Some(&cutoff) = parameters.get("filter_cutoff") {
            // Convert 0.0-1.0 range to Hz (20Hz to Nyquist)
            let cutoff_hz = 20.0 + cutoff as f64 * (self.sample_rate / 2.0 - 20.0);
            self.filter.set_cutoff(cutoff_hz);
        }
        if let Some(&resonance) = parameters.get("filter_resonance") {
            // Convert 0.0-1.0 range to 0.1-10.0 Q factor
            let q = 0.1 + resonance as f64 * 9.9;
            self.filter.set_resonance(q);
        }
    }
    
    pub fn process_sample(&mut self) -> AudioSample {
        if !self.is_active {
            return AudioSample::silence();
        }
        
        // Generate oscillator samples
        let osc1_sample = self.osc1.process_sample();
        let osc2_sample = self.osc2.process_sample();
        
        // Mix oscillators
        let mixed_sample = osc1_sample * (1.0 - self.osc_mix) + osc2_sample * self.osc_mix;
        
        // Apply filter
        let filtered_sample = self.filter.process_sample(mixed_sample);
        
        // Apply envelope
        let envelope_level = self.amp_envelope.process_sample();
        let final_sample = filtered_sample * envelope_level * self.velocity as f64;
        
        // Check if voice should be deactivated
        if !self.amp_envelope.is_active() {
            self.is_active = false;
        }
        
        // Convert to stereo (mono for now)
        AudioSample::mono(final_sample as f32)
    }
    
    pub fn is_active(&self) -> bool {
        self.is_active && self.amp_envelope.is_active()
    }
}