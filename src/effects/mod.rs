pub mod delay;
pub mod reverb;
pub mod distortion;
pub mod chorus;

use crate::synthesis::AudioSample;

#[allow(dead_code)]
pub trait AudioEffect {
    fn process_sample(&mut self, input: AudioSample) -> AudioSample;
    fn reset(&mut self);
    fn set_parameter(&mut self, param: &str, value: f32);
}

#[allow(dead_code)]
pub struct EffectChain {
    effects: Vec<Box<dyn AudioEffect>>,
}

#[allow(dead_code)]
impl EffectChain {
    pub fn new() -> Self {
        Self {
            effects: Vec::new(),
        }
    }
    
    pub fn add_effect(&mut self, effect: Box<dyn AudioEffect>) {
        self.effects.push(effect);
    }
    
    pub fn process_sample(&mut self, input: AudioSample) -> AudioSample {
        let mut output = input;
        for effect in &mut self.effects {
            output = effect.process_sample(output);
        }
        output
    }
    
    pub fn clear(&mut self) {
        self.effects.clear();
    }
    
    pub fn reset_all(&mut self) {
        for effect in &mut self.effects {
            effect.reset();
        }
    }
}