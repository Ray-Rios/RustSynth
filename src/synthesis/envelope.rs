#[derive(Debug, Clone, Copy)]
pub enum EnvelopeStage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

pub struct ADSREnvelope {
    sample_rate: f64,
    stage: EnvelopeStage,
    current_level: f64,
    attack_time: f64,
    decay_time: f64,
    sustain_level: f64,
    release_time: f64,
    attack_increment: f64,
    decay_decrement: f64,
    release_decrement: f64,
}

impl ADSREnvelope {
    pub fn new(sample_rate: f64) -> Self {
        let mut envelope = Self {
            sample_rate,
            stage: EnvelopeStage::Idle,
            current_level: 0.0,
            attack_time: 0.01,  // 10ms
            decay_time: 0.1,    // 100ms
            sustain_level: 0.7, // 70%
            release_time: 0.3,  // 300ms
            attack_increment: 0.0,
            decay_decrement: 0.0,
            release_decrement: 0.0,
        };
        
        envelope.calculate_increments();
        envelope
    }
    
    pub fn set_attack(&mut self, time: f64) {
        self.attack_time = time.max(0.001); // Minimum 1ms
        self.calculate_increments();
    }
    
    pub fn set_decay(&mut self, time: f64) {
        self.decay_time = time.max(0.001);
        self.calculate_increments();
    }
    
    pub fn set_sustain(&mut self, level: f64) {
        self.sustain_level = level.clamp(0.0, 1.0);
    }
    
    pub fn set_release(&mut self, time: f64) {
        self.release_time = time.max(0.001);
        self.calculate_increments();
    }
    
    fn calculate_increments(&mut self) {
        self.attack_increment = 1.0 / (self.attack_time * self.sample_rate);
        self.decay_decrement = (1.0 - self.sustain_level) / (self.decay_time * self.sample_rate);
        self.release_decrement = self.sustain_level / (self.release_time * self.sample_rate);
    }
    
    pub fn note_on(&mut self) {
        self.stage = EnvelopeStage::Attack;
        // Don't reset current_level to allow for retriggering
    }
    
    pub fn note_off(&mut self) {
        self.stage = EnvelopeStage::Release;
        // Store current level as the starting point for release
        self.release_decrement = self.current_level / (self.release_time * self.sample_rate);
    }
    
    pub fn process_sample(&mut self) -> f64 {
        match self.stage {
            EnvelopeStage::Idle => {
                self.current_level = 0.0;
            }
            EnvelopeStage::Attack => {
                self.current_level += self.attack_increment;
                if self.current_level >= 1.0 {
                    self.current_level = 1.0;
                    self.stage = EnvelopeStage::Decay;
                }
            }
            EnvelopeStage::Decay => {
                self.current_level -= self.decay_decrement;
                if self.current_level <= self.sustain_level {
                    self.current_level = self.sustain_level;
                    self.stage = EnvelopeStage::Sustain;
                }
            }
            EnvelopeStage::Sustain => {
                self.current_level = self.sustain_level;
            }
            EnvelopeStage::Release => {
                self.current_level -= self.release_decrement;
                if self.current_level <= 0.0 {
                    self.current_level = 0.0;
                    self.stage = EnvelopeStage::Idle;
                }
            }
        }
        
        self.current_level
    }
    
    pub fn is_active(&self) -> bool {
        !matches!(self.stage, EnvelopeStage::Idle)
    }
}
