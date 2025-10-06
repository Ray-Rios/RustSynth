use crate::synthesis::AudioSample;
use crate::effects::AudioEffect;

// Simple LFO for chorus effect
#[allow(dead_code)]
struct SimpleLFO {
    phase: f64,
    rate: f64,
    sample_rate: f64,
}

#[allow(dead_code)]
impl SimpleLFO {
    fn new(sample_rate: f64) -> Self {
        Self {
            phase: 0.0,
            rate: 2.0,
            sample_rate,
        }
    }
    
    fn set_rate(&mut self, rate: f64) {
        self.rate = rate;
    }
    
    fn set_depth(&mut self, _depth: f64) {
        // Depth is not used in this simple implementation
    }
    
    fn process_sample(&mut self) -> f64 {
        let output = (self.phase * 2.0 * std::f64::consts::PI).sin();
        self.phase += self.rate / self.sample_rate;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        output
    }
}

#[allow(dead_code)]
pub struct Chorus {
    delay_line: Vec<f32>,
    buffer_size: usize,
    write_pos: usize,
    lfo: SimpleLFO,
    depth: f32,
    rate: f32,
    delay_time: f32,
    feedback: f32,
    wet_level: f32,
    dry_level: f32,
    sample_rate: f64,
}

#[allow(dead_code)]
impl Chorus {
    pub fn new(sample_rate: f64) -> Self {
        let buffer_size = (sample_rate * 0.05) as usize; // 50ms max delay
        
        Self {
            delay_line: vec![0.0; buffer_size],
            buffer_size,
            write_pos: 0,
            lfo: SimpleLFO::new(sample_rate),
            depth: 0.002, // 2ms modulation depth
            rate: 0.5,    // 0.5 Hz modulation rate
            delay_time: 0.02, // 20ms base delay
            feedback: 0.1,
            wet_level: 0.5,
            dry_level: 0.7,
            sample_rate,
        }
    }
    
    pub fn set_rate(&mut self, rate: f32) {
        self.rate = rate.clamp(0.1, 10.0);
        self.lfo.set_rate(rate as f64);
    }
    
    pub fn set_depth(&mut self, depth: f32) {
        self.depth = depth.clamp(0.0, 0.01); // Max 10ms modulation
        self.lfo.set_depth(depth as f64);
    }
    
    pub fn set_delay_time(&mut self, delay_time: f32) {
        self.delay_time = delay_time.clamp(0.001, 0.05); // 1ms to 50ms
    }
    
    pub fn set_feedback(&mut self, feedback: f32) {
        self.feedback = feedback.clamp(0.0, 0.95);
    }
    
    pub fn set_wet_level(&mut self, wet: f32) {
        self.wet_level = wet.clamp(0.0, 1.0);
    }
    
    pub fn set_dry_level(&mut self, dry: f32) {
        self.dry_level = dry.clamp(0.0, 1.0);
    }
    
    fn process_channel(&mut self, input: f32) -> f32 {
        // Get LFO modulation
        let lfo_value = self.lfo.process_sample() as f32;
        
        // Calculate modulated delay time
        let modulated_delay = self.delay_time + lfo_value * self.depth;
        let delay_samples = (modulated_delay * self.sample_rate as f32) as f32;
        
        // Calculate fractional delay (for interpolation)
        let delay_int = delay_samples.floor() as usize;
        let delay_frac = delay_samples - delay_samples.floor();
        
        // Calculate read positions
        let read_pos1 = if self.write_pos >= delay_int {
            self.write_pos - delay_int
        } else {
            self.buffer_size + self.write_pos - delay_int
        };
        
        let read_pos2 = (read_pos1 + 1) % self.buffer_size;
        
        // Linear interpolation between samples
        let sample1 = self.delay_line[read_pos1];
        let sample2 = self.delay_line[read_pos2];
        let delayed_sample = sample1 * (1.0 - delay_frac) + sample2 * delay_frac;
        
        // Write to delay line with feedback
        self.delay_line[self.write_pos] = input + delayed_sample * self.feedback;
        
        // Advance write position
        self.write_pos = (self.write_pos + 1) % self.buffer_size;
        
        // Mix dry and wet signals
        input * self.dry_level + delayed_sample * self.wet_level
    }
}

impl AudioEffect for Chorus {
    fn process_sample(&mut self, input: AudioSample) -> AudioSample {
        // Process both channels (could add stereo width by using different LFO phases)
        let left_output = self.process_channel(input.left);
        let right_output = self.process_channel(input.right);
        
        AudioSample::new(left_output, right_output)
    }
    
    fn reset(&mut self) {
        self.delay_line.fill(0.0);
        self.write_pos = 0;
    }
    
    fn set_parameter(&mut self, param: &str, value: f32) {
        match param {
            "rate" => self.set_rate(value),
            "depth" => self.set_depth(value),
            "delay_time" => self.set_delay_time(value),
            "feedback" => self.set_feedback(value),
            "wet_level" => self.set_wet_level(value),
            "dry_level" => self.set_dry_level(value),
            _ => {}
        }
    }
}

// Stereo chorus with different LFO phases for left and right channels
#[allow(dead_code)]
pub struct StereoChorus {
    left_delay: Vec<f32>,
    right_delay: Vec<f32>,
    buffer_size: usize,
    left_write_pos: usize,
    right_write_pos: usize,
    left_lfo: SimpleLFO,
    right_lfo: SimpleLFO,
    depth: f32,
    rate: f32,
    delay_time: f32,
    feedback: f32,
    wet_level: f32,
    dry_level: f32,
    stereo_width: f32,
    sample_rate: f64,
}

#[allow(dead_code)]
impl StereoChorus {
    pub fn new(sample_rate: f64) -> Self {
        let buffer_size = (sample_rate * 0.05) as usize;
        
        let mut left_lfo = SimpleLFO::new(sample_rate);
        let mut right_lfo = SimpleLFO::new(sample_rate);
        
        // Set different phases for stereo effect
        left_lfo.set_rate(0.5);
        right_lfo.set_rate(0.5);
        
        Self {
            left_delay: vec![0.0; buffer_size],
            right_delay: vec![0.0; buffer_size],
            buffer_size,
            left_write_pos: 0,
            right_write_pos: 0,
            left_lfo,
            right_lfo,
            depth: 0.002,
            rate: 0.5,
            delay_time: 0.02,
            feedback: 0.1,
            wet_level: 0.5,
            dry_level: 0.7,
            stereo_width: 1.0,
            sample_rate,
        }
    }
    
    pub fn set_stereo_width(&mut self, width: f32) {
        self.stereo_width = width.clamp(0.0, 2.0);
    }
    
    fn process_left_channel(&mut self, input: f32) -> f32 {
        let lfo_value = self.left_lfo.process_sample() as f32;
        let modulated_delay = self.delay_time + lfo_value * self.depth * self.stereo_width;
        let delay_samples = (modulated_delay * self.sample_rate as f32) as f32;
        
        let delay_int = delay_samples.floor() as usize;
        let delay_frac = delay_samples - delay_samples.floor();
        
        let read_pos1 = if self.left_write_pos >= delay_int {
            self.left_write_pos - delay_int
        } else {
            self.buffer_size + self.left_write_pos - delay_int
        };
        
        let read_pos2 = (read_pos1 + 1) % self.buffer_size;
        
        let sample1 = self.left_delay[read_pos1];
        let sample2 = self.left_delay[read_pos2];
        let delayed_sample = sample1 * (1.0 - delay_frac) + sample2 * delay_frac;
        
        self.left_delay[self.left_write_pos] = input + delayed_sample * self.feedback;
        self.left_write_pos = (self.left_write_pos + 1) % self.buffer_size;
        
        input * self.dry_level + delayed_sample * self.wet_level
    }
    
    fn process_right_channel(&mut self, input: f32) -> f32 {
        let lfo_value = self.right_lfo.process_sample() as f32;
        let modulated_delay = self.delay_time - lfo_value * self.depth * self.stereo_width; // Opposite phase
        let delay_samples = (modulated_delay.max(0.001) * self.sample_rate as f32) as f32;
        
        let delay_int = delay_samples.floor() as usize;
        let delay_frac = delay_samples - delay_samples.floor();
        
        let read_pos1 = if self.right_write_pos >= delay_int {
            self.right_write_pos - delay_int
        } else {
            self.buffer_size + self.right_write_pos - delay_int
        };
        
        let read_pos2 = (read_pos1 + 1) % self.buffer_size;
        
        let sample1 = self.right_delay[read_pos1];
        let sample2 = self.right_delay[read_pos2];
        let delayed_sample = sample1 * (1.0 - delay_frac) + sample2 * delay_frac;
        
        self.right_delay[self.right_write_pos] = input + delayed_sample * self.feedback;
        self.right_write_pos = (self.right_write_pos + 1) % self.buffer_size;
        
        input * self.dry_level + delayed_sample * self.wet_level
    }
}

impl AudioEffect for StereoChorus {
    fn process_sample(&mut self, input: AudioSample) -> AudioSample {
        let left_output = self.process_left_channel(input.left);
        let right_output = self.process_right_channel(input.right);
        
        AudioSample::new(left_output, right_output)
    }
    
    fn reset(&mut self) {
        self.left_delay.fill(0.0);
        self.right_delay.fill(0.0);
        self.left_write_pos = 0;
        self.right_write_pos = 0;
    }
    
    fn set_parameter(&mut self, param: &str, value: f32) {
        match param {
            "rate" => {
                self.rate = value.clamp(0.1, 10.0);
                self.left_lfo.set_rate(self.rate as f64);
                self.right_lfo.set_rate(self.rate as f64);
            }
            "depth" => {
                self.depth = value.clamp(0.0, 0.01);
                self.left_lfo.set_depth(self.depth as f64);
                self.right_lfo.set_depth(self.depth as f64);
            }
            "delay_time" => self.delay_time = value.clamp(0.001, 0.05),
            "feedback" => self.feedback = value.clamp(0.0, 0.95),
            "wet_level" => self.wet_level = value.clamp(0.0, 1.0),
            "dry_level" => self.dry_level = value.clamp(0.0, 1.0),
            "stereo_width" => self.set_stereo_width(value),
            _ => {}
        }
    }
}