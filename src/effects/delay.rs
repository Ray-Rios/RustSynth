use crate::synthesis::AudioSample;
use crate::effects::AudioEffect;

#[allow(dead_code)]
pub struct Delay {
    buffer: Vec<f32>,
    buffer_size: usize,
    write_pos: usize,
    delay_samples: usize,
    feedback: f32,
    wet_level: f32,
    dry_level: f32,
}

impl Delay {
    pub fn new(sample_rate: f64, max_delay_seconds: f64) -> Self {
        let buffer_size = (sample_rate * max_delay_seconds) as usize;
        Self {
            buffer: vec![0.0; buffer_size],
            buffer_size,
            write_pos: 0,
            delay_samples: (sample_rate * 0.25) as usize, // Default 250ms delay
            feedback: 0.3,
            wet_level: 0.3,
            dry_level: 0.7,
        }
    }
    
    pub fn set_delay_time(&mut self, delay_seconds: f64, sample_rate: f64) {
        self.delay_samples = ((delay_seconds * sample_rate) as usize).min(self.buffer_size - 1);
    }

    #[allow(dead_code)]
    pub fn set_feedback(&mut self, feedback: f32) {
        self.feedback = feedback.clamp(0.0, 0.95); // Prevent runaway feedback
    }

    #[allow(dead_code)]
    pub fn set_wet_level(&mut self, wet: f32) {
        self.wet_level = wet.clamp(0.0, 1.0);
    }

    #[allow(dead_code)]
    pub fn set_dry_level(&mut self, dry: f32) {
        self.dry_level = dry.clamp(0.0, 1.0);
    }
}

impl AudioEffect for Delay {
    fn process_sample(&mut self, input: AudioSample) -> AudioSample {
        // Process left and right channels separately
        let left_output = self.process_channel(input.left);
        let right_output = self.process_channel(input.right);
        
        AudioSample::new(left_output, right_output)
    }
    
    fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.write_pos = 0;
    }
    
    fn set_parameter(&mut self, param: &str, value: f32) {
        match param {
            "delay_time" => self.delay_samples = (value * self.buffer_size as f32) as usize,
            "feedback" => self.set_feedback(value),
            "wet_level" => self.set_wet_level(value),
            "dry_level" => self.set_dry_level(value),
            _ => {}
        }
    }
}

impl Delay {
    fn process_channel(&mut self, input: f32) -> f32 {
        // Calculate read position
        let read_pos = if self.write_pos >= self.delay_samples {
            self.write_pos - self.delay_samples
        } else {
            self.buffer_size + self.write_pos - self.delay_samples
        };
        
        // Read delayed sample
        let delayed_sample = self.buffer[read_pos];
        
        // Calculate output with feedback
        let output = input + delayed_sample * self.feedback;
        
        // Write to buffer
        self.buffer[self.write_pos] = output;
        
        // Advance write position
        self.write_pos = (self.write_pos + 1) % self.buffer_size;
        
        // Mix dry and wet signals
        input * self.dry_level + delayed_sample * self.wet_level
    }
}

// Stereo delay with separate left/right delay times
#[allow(dead_code)]
pub struct StereoDelay {
    left_delay: Delay,
    right_delay: Delay,
}

#[allow(dead_code)]
impl StereoDelay {
    pub fn new(sample_rate: f64, max_delay_seconds: f64) -> Self {
        let mut left_delay = Delay::new(sample_rate, max_delay_seconds);
        let mut right_delay = Delay::new(sample_rate, max_delay_seconds);
        
        // Set slightly different delay times for stereo effect
        left_delay.set_delay_time(0.25, sample_rate);
        right_delay.set_delay_time(0.3, sample_rate);
        
        Self {
            left_delay,
            right_delay,
        }
    }
    
    pub fn set_left_delay(&mut self, delay_seconds: f64, sample_rate: f64) {
        self.left_delay.set_delay_time(delay_seconds, sample_rate);
    }
    
    pub fn set_right_delay(&mut self, delay_seconds: f64, sample_rate: f64) {
        self.right_delay.set_delay_time(delay_seconds, sample_rate);
    }
}

impl AudioEffect for StereoDelay {
    fn process_sample(&mut self, input: AudioSample) -> AudioSample {
        let left_output = self.left_delay.process_channel(input.left);
        let right_output = self.right_delay.process_channel(input.right);
        
        AudioSample::new(left_output, right_output)
    }
    
    fn reset(&mut self) {
        self.left_delay.reset();
        self.right_delay.reset();
    }
    
    fn set_parameter(&mut self, param: &str, value: f32) {
        match param {
            "left_delay_time" => self.left_delay.set_parameter("delay_time", value),
            "right_delay_time" => self.right_delay.set_parameter("delay_time", value),
            "feedback" => {
                self.left_delay.set_parameter("feedback", value);
                self.right_delay.set_parameter("feedback", value);
            }
            "wet_level" => {
                self.left_delay.set_parameter("wet_level", value);
                self.right_delay.set_parameter("wet_level", value);
            }
            "dry_level" => {
                self.left_delay.set_parameter("dry_level", value);
                self.right_delay.set_parameter("dry_level", value);
            }
            _ => {}
        }
    }
}