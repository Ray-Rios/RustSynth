use egui::{Context, CentralPanel, SidePanel, TopBottomPanel, Ui, Slider, Button};
use egui_plot::{Plot, Line, PlotPoints};
use std::sync::Arc;
use parking_lot::RwLock;
use anyhow::Result;

use crate::audio::AudioEngine;
use crate::config::Config;
use crate::synthesis::SynthEngine;

pub struct SynthApp {
    audio_engine: AudioEngine,
    config: Config,
    synth_engine: Arc<RwLock<SynthEngine>>,
    
    // GUI state
    current_tab: SynthTab,
    
    // Oscillator parameters
    osc1_wave: f32,
    osc1_freq_mult: f32,
    osc2_wave: f32,
    osc2_freq_mult: f32,
    osc_mix: f32,
    
    // Filter parameters
    filter_cutoff: f32,
    filter_resonance: f32,
    
    // Envelope parameters
    env_attack: f32,
    env_decay: f32,
    env_sustain: f32,
    env_release: f32,
    
    // Effect parameters
    delay_enabled: bool,
    reverb_enabled: bool,
    distortion_enabled: bool,
    chorus_enabled: bool,
    
    // Master parameters
    master_volume: f32,
    
    // Virtual keyboard state
    key_states: [bool; 128], // MIDI note states
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum SynthTab {
    Oscillators,
    Filter,
    Envelope,
    Effects,
    Sequencer,
    Settings,
}

impl SynthApp {
    pub fn new(audio_engine: AudioEngine, config: Config) -> Result<Self> {
        let synth_engine = audio_engine.get_synth_engine();
        
        Ok(Self {
            audio_engine,
            config,
            synth_engine,
            
            current_tab: SynthTab::Oscillators,
            
            // Initialize with default values
            osc1_wave: 0.0,
            osc1_freq_mult: 1.0,
            osc2_wave: 1.0,
            osc2_freq_mult: 1.0,
            osc_mix: 0.5,
            
            filter_cutoff: 0.8,
            filter_resonance: 0.1,
            
            env_attack: 0.01,
            env_decay: 0.1,
            env_sustain: 0.7,
            env_release: 0.3,
            
            delay_enabled: false,
            reverb_enabled: false,
            distortion_enabled: false,
            chorus_enabled: false,
            
            master_volume: 0.7,
            
            key_states: [false; 128],
        })
    }
}

impl eframe::App for SynthApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.draw_top_panel(ctx);
        self.draw_main_content(ctx);
        self.draw_bottom_panel(ctx);
    }
}

impl SynthApp {
    fn draw_top_panel(&mut self, ctx: &Context) {
        TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🎵 Rust Audio Synthesizer");
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Master volume
                    ui.label("Master:");
                    if ui.add(Slider::new(&mut self.master_volume, 0.0..=1.0)
                        .text("Volume")).changed() {
                        let _ = self.audio_engine.set_parameter("master_volume", self.master_volume);
                    }
                    
                    ui.separator();
                    
                    // Voice count display
                    let active_voices = self.synth_engine.read().get_active_voice_count();
                    ui.label(format!("Voices: {}/16", active_voices));
                });
            });
        });
    }
    
    fn draw_main_content(&mut self, ctx: &Context) {
        SidePanel::left("tabs").resizable(false).show(ctx, |ui| {
            ui.vertical(|ui| {
                ui.selectable_value(&mut self.current_tab, SynthTab::Oscillators, "🎛️ Oscillators");
                ui.selectable_value(&mut self.current_tab, SynthTab::Filter, "🔈 Filter");
                ui.selectable_value(&mut self.current_tab, SynthTab::Envelope, "📈 Envelope");
                ui.selectable_value(&mut self.current_tab, SynthTab::Effects, "✨ Effects");
                ui.selectable_value(&mut self.current_tab, SynthTab::Sequencer, "🎼 Sequencer");
                ui.selectable_value(&mut self.current_tab, SynthTab::Settings, "⚙️ Settings");
            });
        });
        
        CentralPanel::default().show(ctx, |ui| {
            match self.current_tab {
                SynthTab::Oscillators => self.draw_oscillator_panel(ui),
                SynthTab::Filter => self.draw_filter_panel(ui),
                SynthTab::Envelope => self.draw_envelope_panel(ui),
                SynthTab::Effects => self.draw_effects_panel(ui),
                SynthTab::Sequencer => self.draw_sequencer_panel(ui),
                SynthTab::Settings => self.draw_settings_panel(ui),
            }
        });
    }
    
    fn draw_oscillator_panel(&mut self, ui: &mut Ui) {
        ui.heading("Oscillators");
        
        ui.columns(2, |columns| {
            // Oscillator 1
            columns[0].group(|ui| {
                ui.heading("Oscillator 1");
                
                ui.horizontal(|ui| {
                    ui.label("Waveform:");
                    let current_wave = self.osc1_wave;
                    let waveform_text = self.waveform_name(current_wave as i32);
                    if ui.add(Slider::new(&mut self.osc1_wave, 0.0..=4.0)
                        .text(waveform_text)).changed() {
                        let _ = self.audio_engine.set_parameter("osc1_wave", self.osc1_wave);
                    }
                });
                
                ui.horizontal(|ui| {
                    ui.label("Frequency:");
                    let current_freq = self.osc1_freq_mult;
                    if ui.add(Slider::new(&mut self.osc1_freq_mult, 0.5..=4.0)
                        .text(format!("{:.2}x", current_freq))).changed() {
                        let _ = self.audio_engine.set_parameter("osc1_freq_mult", self.osc1_freq_mult);
                    }
                });
            });
            
            // Oscillator 2
            columns[1].group(|ui| {
                ui.heading("Oscillator 2");
                
                ui.horizontal(|ui| {
                    ui.label("Waveform:");
                    let current_wave = self.osc2_wave;
                    let waveform_text = self.waveform_name(current_wave as i32);
                    if ui.add(Slider::new(&mut self.osc2_wave, 0.0..=4.0)
                        .text(waveform_text)).changed() {
                        let _ = self.audio_engine.set_parameter("osc2_wave", self.osc2_wave);
                    }
                });
                
                ui.horizontal(|ui| {
                    ui.label("Frequency:");
                    let current_freq = self.osc2_freq_mult;
                    if ui.add(Slider::new(&mut self.osc2_freq_mult, 0.5..=4.0)
                        .text(format!("{:.2}x", current_freq))).changed() {
                        let _ = self.audio_engine.set_parameter("osc2_freq_mult", self.osc2_freq_mult);
                    }
                });
            });
        });
        
        ui.separator();
        
        // Oscillator mix
        ui.horizontal(|ui| {
            ui.label("Oscillator Mix:");
            if ui.add(Slider::new(&mut self.osc_mix, 0.0..=1.0)
                .text("OSC1 ← → OSC2")).changed() {
                let _ = self.audio_engine.set_parameter("osc_mix", self.osc_mix);
            }
        });
        
        ui.separator();
        
        // Waveform visualization
        self.draw_waveform_plot(ui);
    }
    
    fn draw_filter_panel(&mut self, ui: &mut Ui) {
        ui.heading("Filter");
        
        ui.group(|ui| {
            ui.heading("Low-pass Filter");
            
            ui.horizontal(|ui| {
                ui.label("Cutoff:");
                let current_cutoff = self.filter_cutoff;
                if ui.add(Slider::new(&mut self.filter_cutoff, 0.0..=1.0)
                    .text(format!("{:.0} Hz", 20.0 + current_cutoff * (self.audio_engine.get_sample_rate() as f32 / 2.0 - 20.0)))).changed() {
                    let _ = self.audio_engine.set_parameter("filter_cutoff", self.filter_cutoff);
                }
            });
            
            ui.horizontal(|ui| {
                ui.label("Resonance:");
                let current_resonance = self.filter_resonance;
                if ui.add(Slider::new(&mut self.filter_resonance, 0.0..=1.0)
                    .text(format!("{:.2}", current_resonance))).changed() {
                    let _ = self.audio_engine.set_parameter("filter_resonance", self.filter_resonance);
                }
            });
        });
        
        ui.separator();
        
        // Filter frequency response visualization
        self.draw_filter_response(ui);
    }
    
    fn draw_envelope_panel(&mut self, ui: &mut Ui) {
        ui.heading("ADSR Envelope");
        
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label("Attack:");
                let current_attack = self.env_attack;
                if ui.add(Slider::new(&mut self.env_attack, 0.001..=2.0)
                    .text(format!("{:.3}s", current_attack))).changed() {
                    let _ = self.audio_engine.set_parameter("env_attack", self.env_attack);
                }
            });
            
            ui.horizontal(|ui| {
                ui.label("Decay:");
                let current_decay = self.env_decay;
                if ui.add(Slider::new(&mut self.env_decay, 0.001..=2.0)
                    .text(format!("{:.3}s", current_decay))).changed() {
                    let _ = self.audio_engine.set_parameter("env_decay", self.env_decay);
                }
            });
            
            ui.horizontal(|ui| {
                ui.label("Sustain:");
                let current_sustain = self.env_sustain;
                if ui.add(Slider::new(&mut self.env_sustain, 0.0..=1.0)
                    .text(format!("{:.2}", current_sustain))).changed() {
                    let _ = self.audio_engine.set_parameter("env_sustain", self.env_sustain);
                }
            });
            
            ui.horizontal(|ui| {
                ui.label("Release:");
                let current_release = self.env_release;
                if ui.add(Slider::new(&mut self.env_release, 0.001..=4.0)
                    .text(format!("{:.3}s", current_release))).changed() {
                    let _ = self.audio_engine.set_parameter("env_release", self.env_release);
                }
            });
        });
        
        ui.separator();
        
        // Envelope visualization
        self.draw_envelope_plot(ui);
    }
    
    fn draw_effects_panel(&mut self, ui: &mut Ui) {
        ui.heading("Effects");
        
        ui.columns(2, |columns| {
            // Left column
            columns[0].group(|ui| {
                ui.checkbox(&mut self.delay_enabled, "Delay");
                ui.checkbox(&mut self.reverb_enabled, "Reverb");
            });
            
            // Right column
            columns[1].group(|ui| {
                ui.checkbox(&mut self.distortion_enabled, "Distortion");
                ui.checkbox(&mut self.chorus_enabled, "Chorus");
            });
        });
        
        ui.separator();
        ui.label("Effect parameters will be added here");
    }
    
    fn draw_sequencer_panel(&mut self, ui: &mut Ui) {
        ui.heading("Sequencer & DAW");
        ui.label("Sequencer functionality will be implemented here");
        ui.separator();
        
        // Placeholder for sequencer controls
        ui.horizontal(|ui| {
            if ui.button("▶ Play").clicked() {
                // TODO: Start sequencer
            }
            if ui.button("⏸ Stop").clicked() {
                // TODO: Stop sequencer
            }
            if ui.button("⏺ Record").clicked() {
                // TODO: Start recording
            }
        });
    }
    
    fn draw_settings_panel(&mut self, ui: &mut Ui) {
        ui.heading("Settings");
        
        ui.group(|ui| {
            ui.heading("Audio Settings");
            ui.label(format!("Sample Rate: {} Hz", self.config.audio.sample_rate));
            ui.label(format!("Buffer Size: {} samples", self.config.audio.buffer_size));
            ui.label(format!("Channels: {}", self.config.audio.channels));
        });
        
        ui.separator();
        
        ui.group(|ui| {
            ui.heading("MIDI Settings");
            ui.label("MIDI device selection will be added here");
        });
    }
    
    fn draw_bottom_panel(&mut self, ctx: &Context) {
        TopBottomPanel::bottom("bottom_panel").show(ctx, |ui| {
            // Virtual keyboard
            self.draw_virtual_keyboard(ui);
        });
    }
    
    fn draw_virtual_keyboard(&mut self, ui: &mut Ui) {
        ui.heading("Virtual Keyboard");
        
        ui.horizontal(|ui| {
            // Simple virtual keyboard (just octave C4-B4)
            let base_note = 60; // C4
            let key_names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
            
            for (i, &key_name) in key_names.iter().enumerate() {
                let note = base_note + i;
                let is_black_key = key_name.contains('#');
                
                let button_text = if is_black_key {
                    format!("  {}  ", key_name)
                } else {
                    format!(" {} ", key_name)
                };
                
                let button = if is_black_key {
                    Button::new(button_text).fill(egui::Color32::DARK_GRAY)
                } else {
                    Button::new(button_text).fill(egui::Color32::WHITE)
                };
                
                let response = ui.add(button);
                
                if response.clicked() {
                    if !self.key_states[note] {
                        let _ = self.audio_engine.note_on(note as u8, 0.8);
                        self.key_states[note] = true;
                    }
                } else if self.key_states[note] && !response.hovered() {
                    let _ = self.audio_engine.note_off(note as u8);
                    self.key_states[note] = false;
                }
            }
        });
    }
    
    fn draw_waveform_plot(&mut self, ui: &mut Ui) {
        // Generate sample waveform data for visualization
        let points: PlotPoints = (0..512)
            .map(|i| {
                let t = i as f64 / 512.0 * 2.0 * std::f64::consts::PI;
                let y = match self.osc1_wave as i32 {
                    0 => t.sin(), // Sine
                    1 => 2.0 * (t / (2.0 * std::f64::consts::PI)) - 1.0, // Sawtooth
                    2 => if t < std::f64::consts::PI { 1.0 } else { -1.0 }, // Square
                    3 => if t < std::f64::consts::PI { 2.0 * t / std::f64::consts::PI - 1.0 } else { 3.0 - 2.0 * t / std::f64::consts::PI }, // Triangle
                    _ => t.sin(),
                };
                [i as f64, y]
            })
            .collect();
            
        Plot::new("waveform")
            .height(200.0)
            .show(ui, |plot_ui| {
                plot_ui.line(Line::new(points).color(egui::Color32::LIGHT_BLUE));
            });
    }
    
    fn draw_filter_response(&mut self, ui: &mut Ui) {
        // Simple filter response visualization
        let points: PlotPoints = (0..256)
            .map(|i| {
                let freq = i as f64 / 256.0;
                let cutoff = self.filter_cutoff as f64;
                let response = if freq < cutoff {
                    1.0
                } else {
                    1.0 / (1.0 + ((freq - cutoff) * 10.0).powi(2))
                };
                [freq, response]
            })
            .collect();
            
        Plot::new("filter_response")
            .height(150.0)
            .show(ui, |plot_ui| {
                plot_ui.line(Line::new(points).color(egui::Color32::GREEN));
            });
    }
    
    fn draw_envelope_plot(&mut self, ui: &mut Ui) {
        // ADSR envelope visualization
        let total_time = self.env_attack + self.env_decay + 0.5 + self.env_release; // 0.5s sustain
        let points: PlotPoints = (0..512)
            .map(|i| {
                let t = i as f64 / 512.0 * total_time as f64;
                let level = if t < self.env_attack as f64 {
                    t / self.env_attack as f64
                } else if t < (self.env_attack + self.env_decay) as f64 {
                    1.0 - (1.0 - self.env_sustain as f64) * (t - self.env_attack as f64) / self.env_decay as f64
                } else if t < (self.env_attack + self.env_decay + 0.5) as f64 {
                    self.env_sustain as f64
                } else {
                    self.env_sustain as f64 * (1.0 - (t - self.env_attack as f64 - self.env_decay as f64 - 0.5) / self.env_release as f64).max(0.0)
                };
                [t, level]
            })
            .collect();
            
        Plot::new("envelope")
            .height(150.0)
            .show(ui, |plot_ui| {
                plot_ui.line(Line::new(points).color(egui::Color32::YELLOW));
            });
    }
    
    fn waveform_name(&self, wave_type: i32) -> &'static str {
        match wave_type {
            0 => "Sine",
            1 => "Sawtooth",
            2 => "Square",
            3 => "Triangle",
            4 => "Noise",
            _ => "Sine",
        }
    }
}