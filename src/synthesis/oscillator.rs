use std::f64::consts::PI;

#[derive(Debug, Clone, Copy)]
pub enum WaveformType {
    Sine = 0,
    Sawtooth = 1,
    Square = 2,
    Triangle = 3,
    Noise = 4,
}

impl From<f32> for WaveformType {
    fn from(value: f32) -> Self {
        match value as i32 {
            0 => WaveformType::Sine,
            1 => WaveformType::Sawtooth,
            2 => WaveformType::Square,
            3 => WaveformType::Triangle,
            4 => WaveformType::Noise,
            _ => WaveformType::Sine,
        }
    }
}

pub struct Oscillator {
    sample_rate: f64,
    frequency: f64,
    phase: f64,
    waveform: WaveformType,
    amplitude: f64,
    frequency_multiplier: f64,
}

impl Oscillator {
    pub fn new(sample_rate: f64) -> Self {
        Self {
            sample_rate,
            frequency: 440.0,
            phase: 0.0,
            waveform: WaveformType::Sine,
            amplitude: 1.0,
            frequency_multiplier: 1.0,
        }
    }
    
    pub fn set_frequency(&mut self, frequency: f64) {
        self.frequency = frequency;
    }
    
    pub fn set_waveform(&mut self, waveform: WaveformType) {
        self.waveform = waveform;
    }
    
    pub fn set_frequency_multiplier(&mut self, multiplier: f64) {
        self.frequency_multiplier = multiplier;
    }
    
    pub fn process_sample(&mut self) -> f64 {
        let effective_frequency = self.frequency * self.frequency_multiplier;
        let sample = self.generate_waveform() * self.amplitude;
        
        // Advance phase
        self.phase += 2.0 * PI * effective_frequency / self.sample_rate;
        
        // Keep phase in [0, 2π] range
        if self.phase >= 2.0 * PI {
            self.phase -= 2.0 * PI;
        }
        
        sample
    }
    
    fn generate_waveform(&self) -> f64 {
        match self.waveform {
            WaveformType::Sine => self.phase.sin(),
            WaveformType::Sawtooth => {
                // Sawtooth: ramp from -1 to 1
                2.0 * (self.phase / (2.0 * PI)) - 1.0
            }
            WaveformType::Square => {
                // Square wave
                if self.phase < PI { 1.0 } else { -1.0 }
            }
            WaveformType::Triangle => {
                // Triangle wave
                if self.phase < PI {
                    2.0 * self.phase / PI - 1.0
                } else {
                    3.0 - 2.0 * self.phase / PI
                }
            }
            WaveformType::Noise => {
                // Simple noise generator (not truly random in real-time audio)
                (self.phase * 12345.6789).sin() * 0.5 + 
                (self.phase * 23456.7890).cos() * 0.3 +
                (self.phase * 34567.8901).sin() * 0.2
            }
        }
    }
    
    pub fn reset_phase(&mut self) {
        self.phase = 0.0;
    }
}