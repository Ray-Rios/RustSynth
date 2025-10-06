use crate::synthesis::AudioSample;
use crate::effects::AudioEffect;

#[allow(dead_code)]
pub struct SimpleReverb {
    // Comb filters for reverb tail
    comb_filters: Vec<CombFilter>,
    // Allpass filters for early reflections
    allpass_filters: Vec<AllpassFilter>,
    // Reverb parameters
    room_size: f32,
    damping: f32,
    wet_level: f32,
    dry_level: f32,
}

#[allow(dead_code)]
impl SimpleReverb {
    pub fn new(sample_rate: f64) -> Self {
        let mut reverb = Self {
            comb_filters: Vec::new(),
            allpass_filters: Vec::new(),
            room_size: 0.5,
            damping: 0.5,
            wet_level: 0.3,
            dry_level: 0.7,
        };
        
        // Initialize comb filters with different delay times
        let comb_delays = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
        for &delay in &comb_delays {
            let adjusted_delay = (delay as f64 * sample_rate / 44100.0) as usize;
            reverb.comb_filters.push(CombFilter::new(adjusted_delay));
        }
        
        // Initialize allpass filters
        let allpass_delays = [556, 441, 341, 225];
        for &delay in &allpass_delays {
            let adjusted_delay = (delay as f64 * sample_rate / 44100.0) as usize;
            reverb.allpass_filters.push(AllpassFilter::new(adjusted_delay));
        }
        
        reverb.update_parameters();
        reverb
    }
    
    pub fn set_room_size(&mut self, size: f32) {
        self.room_size = size.clamp(0.0, 1.0);
        self.update_parameters();
    }
    
    pub fn set_damping(&mut self, damping: f32) {
        self.damping = damping.clamp(0.0, 1.0);
        self.update_parameters();
    }
    
    pub fn set_wet_level(&mut self, wet: f32) {
        self.wet_level = wet.clamp(0.0, 1.0);
    }
    
    pub fn set_dry_level(&mut self, dry: f32) {
        self.dry_level = dry.clamp(0.0, 1.0);
    }
    
    fn update_parameters(&mut self) {
        let feedback = 0.28 + self.room_size * 0.7;
        let damp = self.damping * 0.4;
        
        for comb in &mut self.comb_filters {
            comb.set_feedback(feedback);
            comb.set_damping(damp);
        }
        
        for allpass in &mut self.allpass_filters {
            allpass.set_feedback(0.5);
        }
    }
}

impl AudioEffect for SimpleReverb {
    fn process_sample(&mut self, input: AudioSample) -> AudioSample {
        // Process through comb filters (parallel)
        let mut comb_output = 0.0;
        for comb in &mut self.comb_filters {
            comb_output += comb.process(input.left);
        }
        
        // Process through allpass filters (series)
        let mut allpass_output = comb_output;
        for allpass in &mut self.allpass_filters {
            allpass_output = allpass.process(allpass_output);
        }
        
        // Mix dry and wet signals
        let wet_signal = allpass_output * self.wet_level;
        let dry_signal = input.left * self.dry_level;
        let final_output = dry_signal + wet_signal;
        
        // For now, output mono (same for both channels)
        AudioSample::new(final_output, final_output)
    }
    
    fn reset(&mut self) {
        for comb in &mut self.comb_filters {
            comb.reset();
        }
        for allpass in &mut self.allpass_filters {
            allpass.reset();
        }
    }
    
    fn set_parameter(&mut self, param: &str, value: f32) {
        match param {
            "room_size" => self.set_room_size(value),
            "damping" => self.set_damping(value),
            "wet_level" => self.set_wet_level(value),
            "dry_level" => self.set_dry_level(value),
            _ => {}
        }
    }
}

// Comb filter for reverb
#[allow(dead_code)]
struct CombFilter {
    buffer: Vec<f32>,
    buffer_size: usize,
    index: usize,
    feedback: f32,
    filter_store: f32,
    damp1: f32,
    damp2: f32,
}

#[allow(dead_code)]
impl CombFilter {
    fn new(buffer_size: usize) -> Self {
        Self {
            buffer: vec![0.0; buffer_size],
            buffer_size,
            index: 0,
            feedback: 0.5,
            filter_store: 0.0,
            damp1: 0.5,
            damp2: 0.5,
        }
    }
    
    fn set_feedback(&mut self, feedback: f32) {
        self.feedback = feedback;
    }
    
    fn set_damping(&mut self, damping: f32) {
        self.damp1 = damping;
        self.damp2 = 1.0 - damping;
    }
    
    fn process(&mut self, input: f32) -> f32 {
        let output = self.buffer[self.index];
        
        // Apply damping filter
        self.filter_store = output * self.damp2 + self.filter_store * self.damp1;
        
        self.buffer[self.index] = input + self.filter_store * self.feedback;
        self.index = (self.index + 1) % self.buffer_size;
        
        output
    }
    
    fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.index = 0;
        self.filter_store = 0.0;
    }
}

// Allpass filter for reverb
#[allow(dead_code)]
struct AllpassFilter {
    buffer: Vec<f32>,
    buffer_size: usize,
    index: usize,
    feedback: f32,
}

#[allow(dead_code)]
impl AllpassFilter {
    fn new(buffer_size: usize) -> Self {
        Self {
            buffer: vec![0.0; buffer_size],
            buffer_size,
            index: 0,
            feedback: 0.5,
        }
    }
    
    fn set_feedback(&mut self, feedback: f32) {
        self.feedback = feedback;
    }
    
    fn process(&mut self, input: f32) -> f32 {
        let delayed = self.buffer[self.index];
        let output = -input + delayed;
        
        self.buffer[self.index] = input + delayed * self.feedback;
        self.index = (self.index + 1) % self.buffer_size;
        
        output
    }
    
    fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.index = 0;
    }
}