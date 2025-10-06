use midir::{MidiInput, MidiOutput, Ignore};
use wmidi::MidiMessage;
use crossbeam::channel::{Receiver, unbounded};
use anyhow::Result;

use crate::audio::AudioEngine;

#[allow(dead_code)]
pub struct MidiHandler {
    _input_connection: Option<midir::MidiInputConnection<()>>,
    _output_connection: Option<midir::MidiOutputConnection>,
    input_ports: Vec<String>,
    output_ports: Vec<String>,
    event_receiver: Receiver<MidiEvent>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum MidiEvent {
    NoteOn { note: u8, velocity: u8 },
    NoteOff { note: u8 },
    ControlChange { controller: u8, value: u8 },
    PitchBend { value: u16 },
    ProgramChange { program: u8 },
}

#[allow(dead_code)]
impl MidiHandler {
    pub fn new() -> Result<Self> {
        let mut midi_in = MidiInput::new("RustSynth Input")?;
        midi_in.ignore(Ignore::None);
        
        let midi_out = MidiOutput::new("RustSynth Output")?;
        
        // Get available ports
        let in_ports = midi_in.ports();
        let out_ports = midi_out.ports();
        
        let input_ports: Vec<String> = in_ports
            .iter()
            .map(|p| midi_in.port_name(p).unwrap_or_else(|_| "Unknown".to_string()))
            .collect();
            
        let output_ports: Vec<String> = out_ports
            .iter()
            .map(|p| midi_out.port_name(p).unwrap_or_else(|_| "Unknown".to_string()))
            .collect();
        
        let (event_sender, event_receiver) = unbounded();
        
        // Try to connect to the first available input port
        let input_connection = if !in_ports.is_empty() {
            let in_port = &in_ports[0];
            match midi_in.connect(in_port, "midi-input", move |_stamp, message, _| {
                if let Ok(midi_message) = MidiMessage::try_from(message) {
                    let event = Self::convert_midi_message(midi_message);
                    if let Some(event) = event {
                        let _ = event_sender.send(event);
                    }
                }
            }, ()) {
                Ok(conn) => Some(conn),
                Err(e) => {
                    log::warn!("Failed to connect to MIDI input: {}", e);
                    None
                }
            }
        } else {
            None
        };
        
        // Try to connect to the first available output port
        let output_connection = if !out_ports.is_empty() {
            let out_port = &out_ports[0];
            match midi_out.connect(out_port, "midi-output") {
                Ok(conn) => Some(conn),
                Err(e) => {
                    log::warn!("Failed to connect to MIDI output: {}", e);
                    None
                }
            }
        } else {
            None
        };
        
        Ok(Self {
            _input_connection: input_connection,
            _output_connection: output_connection,
            input_ports,
            output_ports,
            event_receiver,
        })
    }
    
    fn convert_midi_message(message: MidiMessage<'_>) -> Option<MidiEvent> {
        match message {
            MidiMessage::NoteOn(_channel, note, velocity) => {
                Some(MidiEvent::NoteOn {
                    note: note.into(),
                    velocity: velocity.into(),
                })
            }
            MidiMessage::NoteOff(_channel, note, _velocity) => {
                Some(MidiEvent::NoteOff {
                    note: note.into(),
                })
            }
            MidiMessage::ControlChange(_channel, controller, value) => {
                Some(MidiEvent::ControlChange {
                    controller: controller.into(),
                    value: value.into(),
                })
            }
            MidiMessage::PitchBendChange(_channel, value) => {
                Some(MidiEvent::PitchBend {
                    value: value.into(),
                })
            }
            MidiMessage::ProgramChange(_channel, program) => {
                Some(MidiEvent::ProgramChange {
                    program: program.into(),
                })
            }
            _ => None,
        }
    }
    
    pub fn process_events(&self, audio_engine: &AudioEngine) -> Result<()> {
        while let Ok(event) = self.event_receiver.try_recv() {
            match event {
                MidiEvent::NoteOn { note, velocity } => {
                    let velocity_f32 = velocity as f32 / 127.0;
                    audio_engine.note_on(note, velocity_f32)?;
                }
                MidiEvent::NoteOff { note } => {
                    audio_engine.note_off(note)?;
                }
                MidiEvent::ControlChange { controller, value } => {
                    // Map common MIDI controllers to synth parameters
                    let value_f32 = value as f32 / 127.0;
                    match controller {
                        1 => audio_engine.set_parameter("filter_cutoff", value_f32)?, // Mod wheel -> Filter cutoff
                        7 => audio_engine.set_parameter("master_volume", value_f32)?, // Volume
                        74 => audio_engine.set_parameter("filter_cutoff", value_f32)?, // Filter cutoff
                        71 => audio_engine.set_parameter("filter_resonance", value_f32)?, // Filter resonance
                        73 => audio_engine.set_parameter("env_attack", value_f32 * 2.0)?, // Attack time
                        75 => audio_engine.set_parameter("env_decay", value_f32 * 2.0)?, // Decay time
                        _ => {} // Ignore other controllers for now
                    }
                }
                MidiEvent::PitchBend { value } => {
                    // Implement pitch bend if needed
                    let _bend_amount = (value as f32 - 8192.0) / 8192.0; // -1.0 to 1.0
                    // TODO: Apply pitch bend to oscillators
                }
                MidiEvent::ProgramChange { program: _ } => {
                    // TODO: Implement preset switching
                }
            }
        }
        Ok(())
    }
    
    pub fn get_input_ports(&self) -> &[String] {
        &self.input_ports
    }
    
    pub fn get_output_ports(&self) -> &[String] {
        &self.output_ports
    }
}