use crate::synthesis::AudioSample;
use crate::effects::AudioEffect;

#[allow(dead_code)]
pub struct Distortion {
    drive: f32,
    output_level: f32,
    distortion_type: DistortionType,
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub enum DistortionType {
    Overdrive,
    Fuzz,
    Bitcrush,
    WaveShaper,
}

#[allow(dead_code)]
impl Distortion {
    pub fn new() -> Self {
        Self {
            drive: 1.0,
            output_level: 1.0,
            distortion_type: DistortionType::Overdrive,
        }
    }
    
    pub fn set_drive(&mut self, drive: f32) {
        self.drive = drive.clamp(0.1, 10.0);
    }
    
    pub fn set_output_level(&mut self, level: f32) {
        self.output_level = level.clamp(0.0, 2.0);
    }
    
    pub fn set_type(&mut self, distortion_type: DistortionType) {
        self.distortion_type = distortion_type;
    }
    
    fn apply_distortion(&self, input: f32) -> f32 {
        let driven_input = input * self.drive;
        
        let distorted = match self.distortion_type {
            DistortionType::Overdrive => self.overdrive(driven_input),
            DistortionType::Fuzz => self.fuzz(driven_input),
            DistortionType::Bitcrush => self.bitcrush(driven_input),
            DistortionType::WaveShaper => self.waveshaper(driven_input),
        };
        
        distorted * self.output_level
    }
    
    fn overdrive(&self, input: f32) -> f32 {
        // Soft clipping
        if input > 0.0 {
            1.0 - (-input).exp()
        } else {
            -1.0 + input.exp()
        }
    }
    
    fn fuzz(&self, input: f32) -> f32 {
        // Hard clipping with asymmetric behavior
        if input > 0.7 {
            0.7
        } else if input < -0.5 {
            -0.5
        } else {
            input
        }
    }
    
    fn bitcrush(&self, input: f32) -> f32 {
        // Reduce bit depth for digital distortion
        let bits = 4.0; // Effective bit depth
        let levels = 2.0_f32.powf(bits);
        ((input * levels).round() / levels).clamp(-1.0, 1.0)
    }
    
    fn waveshaper(&self, input: f32) -> f32 {
        // Polynomial waveshaping
        let x = input.clamp(-1.0, 1.0);
        x - (x.powi(3) / 3.0)
    }
}

impl AudioEffect for Distortion {
    fn process_sample(&mut self, input: AudioSample) -> AudioSample {
        let left_output = self.apply_distortion(input.left);
        let right_output = self.apply_distortion(input.right);
        
        AudioSample::new(left_output, right_output)
    }
    
    fn reset(&mut self) {
        // Distortion is stateless, nothing to reset
    }
    
    fn set_parameter(&mut self, param: &str, value: f32) {
        match param {
            "drive" => self.set_drive(value),
            "output_level" => self.set_output_level(value),
            "type" => {
                self.distortion_type = match value as i32 {
                    0 => DistortionType::Overdrive,
                    1 => DistortionType::Fuzz,
                    2 => DistortionType::Bitcrush,
                    3 => DistortionType::WaveShaper,
                    _ => DistortionType::Overdrive,
                };
            }
            _ => {}
        }
    }
}

// Multi-band distortion for more complex effects
#[allow(dead_code)]
pub struct MultibandDistortion {
    low_band: Distortion,
    mid_band: Distortion,
    high_band: Distortion,
    crossover_low: f32,
    crossover_high: f32,
    // Simple filters for band splitting (in a real implementation, use proper crossover filters)
    low_filter: SimpleLowpass,
    high_filter: SimpleHighpass,
}

#[allow(dead_code)]
impl MultibandDistortion {
    pub fn new(sample_rate: f64) -> Self {
        Self {
            low_band: Distortion::new(),
            mid_band: Distortion::new(),
            high_band: Distortion::new(),
            crossover_low: 300.0,
            crossover_high: 3000.0,
            low_filter: SimpleLowpass::new(sample_rate, 300.0),
            high_filter: SimpleHighpass::new(sample_rate, 3000.0),
        }
    }
    
    pub fn set_crossover_frequencies(&mut self, low: f32, high: f32) {
        self.crossover_low = low;
        self.crossover_high = high;
        self.low_filter.set_frequency(low as f64);
        self.high_filter.set_frequency(high as f64);
    }
}

impl AudioEffect for MultibandDistortion {
    fn process_sample(&mut self, input: AudioSample) -> AudioSample {
        // Simple band splitting (not perfect, but functional)
        let low_sample = AudioSample::new(
            self.low_filter.process(input.left),
            self.low_filter.process(input.right),
        );
        
        let high_sample = AudioSample::new(
            self.high_filter.process(input.left),
            self.high_filter.process(input.right),
        );
        
        let mid_sample = AudioSample::new(
            input.left - low_sample.left - high_sample.left,
            input.right - low_sample.right - high_sample.right,
        );
        
        // Apply distortion to each band
        let distorted_low = self.low_band.process_sample(low_sample);
        let distorted_mid = self.mid_band.process_sample(mid_sample);
        let distorted_high = self.high_band.process_sample(high_sample);
        
        // Sum the bands
        AudioSample::new(
            distorted_low.left + distorted_mid.left + distorted_high.left,
            distorted_low.right + distorted_mid.right + distorted_high.right,
        )
    }
    
    fn reset(&mut self) {
        self.low_band.reset();
        self.mid_band.reset();
        self.high_band.reset();
        self.low_filter.reset();
        self.high_filter.reset();
    }
    
    fn set_parameter(&mut self, param: &str, value: f32) {
        if param.starts_with("low_") {
            self.low_band.set_parameter(&param[4..], value);
        } else if param.starts_with("mid_") {
            self.mid_band.set_parameter(&param[4..], value);
        } else if param.starts_with("high_") {
            self.high_band.set_parameter(&param[5..], value);
        }
    }
}

// Simple filter implementations for multiband processing
#[allow(dead_code)]
struct SimpleLowpass {
    prev_output: f32,
    cutoff: f64,
    sample_rate: f64,
    alpha: f32,
}

#[allow(dead_code)]
impl SimpleLowpass {
    fn new(sample_rate: f64, cutoff: f64) -> Self {
        let mut filter = Self {
            prev_output: 0.0,
            cutoff,
            sample_rate,
            alpha: 0.0,
        };
        filter.update_alpha();
        filter
    }
    
    fn set_frequency(&mut self, cutoff: f64) {
        self.cutoff = cutoff;
        self.update_alpha();
    }
    
    fn update_alpha(&mut self) {
        let dt = 1.0 / self.sample_rate;
        let rc = 1.0 / (2.0 * std::f64::consts::PI * self.cutoff);
        self.alpha = (dt / (rc + dt)) as f32;
    }
    
    fn process(&mut self, input: f32) -> f32 {
        self.prev_output = self.prev_output + self.alpha * (input - self.prev_output);
        self.prev_output
    }
    
    fn reset(&mut self) {
        self.prev_output = 0.0;
    }
}

#[allow(dead_code)]
struct SimpleHighpass {
    prev_input: f32,
    prev_output: f32,
    cutoff: f64,
    sample_rate: f64,
    alpha: f32,
}

#[allow(dead_code)]
impl SimpleHighpass {
    fn new(sample_rate: f64, cutoff: f64) -> Self {
        let mut filter = Self {
            prev_input: 0.0,
            prev_output: 0.0,
            cutoff,
            sample_rate,
            alpha: 0.0,
        };
        filter.update_alpha();
        filter
    }
    
    fn set_frequency(&mut self, cutoff: f64) {
        self.cutoff = cutoff;
        self.update_alpha();
    }
    
    fn update_alpha(&mut self) {
        let dt = 1.0 / self.sample_rate;
        let rc = 1.0 / (2.0 * std::f64::consts::PI * self.cutoff);
        self.alpha = (rc / (rc + dt)) as f32;
    }
    
    fn process(&mut self, input: f32) -> f32 {
        let output = self.alpha * (self.prev_output + input - self.prev_input);
        self.prev_input = input;
        self.prev_output = output;
        output
    }
    
    fn reset(&mut self) {
        self.prev_input = 0.0;
        self.prev_output = 0.0;
    }
}