use std::f64::consts::PI;

#[derive(Debug, Clone, Copy)]
pub enum FilterType {
    LowPass,
    #[allow(dead_code)]
    HighPass,
    #[allow(dead_code)]
    BandPass,
    #[allow(dead_code)]
    Notch,
}

pub struct BiquadFilter {
    filter_type: FilterType,
    sample_rate: f64,
    cutoff_frequency: f64,
    resonance: f64,
    
    // Biquad coefficients
    a0: f64,
    a1: f64,
    a2: f64,
    b1: f64,
    b2: f64,
    
    // Delay line (previous samples)
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl BiquadFilter {
    pub fn new(sample_rate: f64, filter_type: FilterType) -> Self {
        let mut filter = Self {
            filter_type,
            sample_rate,
            cutoff_frequency: 1000.0,
            resonance: 0.7,
            a0: 1.0,
            a1: 0.0,
            a2: 0.0,
            b1: 0.0,
            b2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        };
        
        filter.update_coefficients();
        filter
    }
    
    pub fn set_cutoff(&mut self, frequency: f64) {
        self.cutoff_frequency = frequency.clamp(20.0, self.sample_rate / 2.0 - 1.0);
        self.update_coefficients();
    }
    
    pub fn set_resonance(&mut self, resonance: f64) {
        self.resonance = resonance.clamp(0.1, 10.0);
        self.update_coefficients();
    }
    
    fn update_coefficients(&mut self) {
        let omega = 2.0 * PI * self.cutoff_frequency / self.sample_rate;
        let sin_omega = omega.sin();
        let cos_omega = omega.cos();
        let alpha = sin_omega / (2.0 * self.resonance);
        
        match self.filter_type {
            FilterType::LowPass => {
                let b0 = (1.0 - cos_omega) / 2.0;
                let b1 = 1.0 - cos_omega;
                let b2 = (1.0 - cos_omega) / 2.0;
                let a0 = 1.0 + alpha;
                let a1 = -2.0 * cos_omega;
                let a2 = 1.0 - alpha;
                
                self.a0 = b0 / a0;
                self.a1 = b1 / a0;
                self.a2 = b2 / a0;
                self.b1 = a1 / a0;
                self.b2 = a2 / a0;
            }
            FilterType::HighPass => {
                let b0 = (1.0 + cos_omega) / 2.0;
                let b1 = -(1.0 + cos_omega);
                let b2 = (1.0 + cos_omega) / 2.0;
                let a0 = 1.0 + alpha;
                let a1 = -2.0 * cos_omega;
                let a2 = 1.0 - alpha;
                
                self.a0 = b0 / a0;
                self.a1 = b1 / a0;
                self.a2 = b2 / a0;
                self.b1 = a1 / a0;
                self.b2 = a2 / a0;
            }
            FilterType::BandPass => {
                let b0 = alpha;
                let b1 = 0.0;
                let b2 = -alpha;
                let a0 = 1.0 + alpha;
                let a1 = -2.0 * cos_omega;
                let a2 = 1.0 - alpha;
                
                self.a0 = b0 / a0;
                self.a1 = b1 / a0;
                self.a2 = b2 / a0;
                self.b1 = a1 / a0;
                self.b2 = a2 / a0;
            }
            FilterType::Notch => {
                let b0 = 1.0;
                let b1 = -2.0 * cos_omega;
                let b2 = 1.0;
                let a0 = 1.0 + alpha;
                let a1 = -2.0 * cos_omega;
                let a2 = 1.0 - alpha;
                
                self.a0 = b0 / a0;
                self.a1 = b1 / a0;
                self.a2 = b2 / a0;
                self.b1 = a1 / a0;
                self.b2 = a2 / a0;
            }
        }
    }
    
    pub fn process_sample(&mut self, input: f64) -> f64 {
        // Biquad difference equation:
        // y[n] = a0*x[n] + a1*x[n-1] + a2*x[n-2] - b1*y[n-1] - b2*y[n-2]
        
        let output = self.a0 * input + self.a1 * self.x1 + self.a2 * self.x2 
                   - self.b1 * self.y1 - self.b2 * self.y2;
        
        // Update delay line
        self.x2 = self.x1;
        self.x1 = input;
        self.y2 = self.y1;
        self.y1 = output;
        
        output
    }
}
