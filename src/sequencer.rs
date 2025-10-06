use std::collections::HashMap;
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct Sequence {
    pub name: String,
    pub tracks: Vec<Track>,
    pub tempo: f64, // BPM
    pub time_signature: (u8, u8), // (numerator, denominator)
    pub length_bars: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct Track {
    pub name: String,
    pub channel: u8,
    pub events: Vec<SequenceEvent>,
    pub muted: bool,
    pub volume: f32,
    pub pan: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct SequenceEvent {
    pub timestamp: f64, // Position in beats
    pub event_type: EventType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum EventType {
    NoteOn { note: u8, velocity: f32, duration: f64 },
    NoteOff { note: u8 },
    ControlChange { controller: u8, value: f32 },
    ParameterChange { parameter: String, value: f32 },
}

#[allow(dead_code)]
pub struct Sequencer {
    sequence: Option<Sequence>,
    is_playing: bool,
    is_recording: bool,
    current_position: f64, // Current position in beats
    start_time: Option<Instant>,
    tempo: f64,
    loop_enabled: bool,
    loop_start: f64,
    loop_end: f64,
    
    // Recording state
    recording_track: Option<usize>,
    recorded_events: Vec<SequenceEvent>,
    recording_start_time: Option<Instant>,
}

impl Default for Sequence {
    fn default() -> Self {
        Self {
            name: "New Sequence".to_string(),
            tracks: vec![
                Track {
                    name: "Track 1".to_string(),
                    channel: 0,
                    events: Vec::new(),
                    muted: false,
                    volume: 1.0,
                    pan: 0.0,
                }
            ],
            tempo: 120.0,
            time_signature: (4, 4),
            length_bars: 8,
        }
    }
}

#[allow(dead_code)]
impl Sequencer {
    pub fn new() -> Self {
        Self {
            sequence: Some(Sequence::default()),
            is_playing: false,
            is_recording: false,
            current_position: 0.0,
            start_time: None,
            tempo: 120.0,
            loop_enabled: false,
            loop_start: 0.0,
            loop_end: 32.0, // 8 bars of 4/4
            recording_track: None,
            recorded_events: Vec::new(),
            recording_start_time: None,
        }
    }
    
    pub fn play(&mut self) {
        if !self.is_playing {
            self.is_playing = true;
            self.start_time = Some(Instant::now());
        }
    }
    
    pub fn stop(&mut self) {
        self.is_playing = false;
        self.is_recording = false;
        self.current_position = 0.0;
        self.start_time = None;
        self.recording_start_time = None;
    }
    
    pub fn pause(&mut self) {
        self.is_playing = false;
        self.start_time = None;
    }
    
    pub fn record(&mut self, track_index: usize) {
        if let Some(sequence) = &self.sequence {
            if track_index < sequence.tracks.len() {
                self.is_recording = true;
                self.recording_track = Some(track_index);
                self.recording_start_time = Some(Instant::now());
                self.recorded_events.clear();
                
                // Auto-start playback when recording
                if !self.is_playing {
                    self.play();
                }
            }
        }
    }
    
    pub fn stop_recording(&mut self) {
        if self.is_recording {
            self.is_recording = false;
            
            // Add recorded events to the track
            if let (Some(track_index), Some(sequence)) = (self.recording_track, &mut self.sequence) {
                if track_index < sequence.tracks.len() {
                    sequence.tracks[track_index].events.extend(self.recorded_events.drain(..));
                    
                    // Sort events by timestamp
                    sequence.tracks[track_index].events.sort_by(|a, b| {
                        a.timestamp.partial_cmp(&b.timestamp).unwrap()
                    });
                }
            }
            
            self.recording_track = None;
            self.recording_start_time = None;
        }
    }
    
    pub fn update(&mut self) -> Vec<EventType> {
        let mut events_to_play = Vec::new();
        
        if self.is_playing {
            if let Some(start_time) = self.start_time {
                let elapsed = start_time.elapsed();
                let beats_per_second = self.tempo / 60.0;
                let new_position = elapsed.as_secs_f64() * beats_per_second;
                
                // Handle looping
                let effective_position = if self.loop_enabled {
                    if new_position >= self.loop_end {
                        let loop_length = self.loop_end - self.loop_start;
                        self.loop_start + ((new_position - self.loop_start) % loop_length)
                    } else {
                        new_position
                    }
                } else {
                    new_position
                };
                
                // Check for events that should be triggered
                if let Some(sequence) = &self.sequence {
                    for track in &sequence.tracks {
                        if !track.muted {
                            for event in &track.events {
                                if event.timestamp > self.current_position && event.timestamp <= effective_position {
                                    events_to_play.push(event.event_type.clone());
                                }
                            }
                        }
                    }
                }
                
                self.current_position = effective_position;
            }
        }
        
        events_to_play
    }
    
    pub fn record_event(&mut self, event_type: EventType) {
        if self.is_recording {
            if let Some(recording_start) = self.recording_start_time {
                let elapsed = recording_start.elapsed();
                let beats_per_second = self.tempo / 60.0;
                let timestamp = elapsed.as_secs_f64() * beats_per_second;
                
                self.recorded_events.push(SequenceEvent {
                    timestamp,
                    event_type,
                });
            }
        }
    }
    
    pub fn set_tempo(&mut self, tempo: f64) {
        self.tempo = tempo;
        if let Some(sequence) = &mut self.sequence {
            sequence.tempo = tempo;
        }
    }
    
    pub fn set_loop(&mut self, start: f64, end: f64) {
        self.loop_start = start;
        self.loop_end = end;
        self.loop_enabled = true;
    }
    
    pub fn disable_loop(&mut self) {
        self.loop_enabled = false;
    }
    
    pub fn set_position(&mut self, position: f64) {
        self.current_position = position;
        if self.is_playing {
            self.start_time = Some(Instant::now() - Duration::from_secs_f64(position / (self.tempo / 60.0)));
        }
    }
    
    pub fn add_track(&mut self, name: String) {
        if let Some(sequence) = &mut self.sequence {
            let channel = sequence.tracks.len() as u8;
            sequence.tracks.push(Track {
                name,
                channel,
                events: Vec::new(),
                muted: false,
                volume: 1.0,
                pan: 0.0,
            });
        }
    }
    
    pub fn remove_track(&mut self, index: usize) {
        if let Some(sequence) = &mut self.sequence {
            if index < sequence.tracks.len() && sequence.tracks.len() > 1 {
                sequence.tracks.remove(index);
                
                // Update channel numbers
                for (i, track) in sequence.tracks.iter_mut().enumerate() {
                    track.channel = i as u8;
                }
            }
        }
    }
    
    pub fn clear_track(&mut self, track_index: usize) {
        if let Some(sequence) = &mut self.sequence {
            if track_index < sequence.tracks.len() {
                sequence.tracks[track_index].events.clear();
            }
        }
    }
    
    pub fn quantize_track(&mut self, track_index: usize, grid_size: f64) {
        if let Some(sequence) = &mut self.sequence {
            if track_index < sequence.tracks.len() {
                for event in &mut sequence.tracks[track_index].events {
                    event.timestamp = (event.timestamp / grid_size).round() * grid_size;
                }
                
                // Re-sort after quantization
                sequence.tracks[track_index].events.sort_by(|a, b| {
                    a.timestamp.partial_cmp(&b.timestamp).unwrap()
                });
            }
        }
    }
    
    // Getters
    pub fn is_playing(&self) -> bool {
        self.is_playing
    }
    
    pub fn is_recording(&self) -> bool {
        self.is_recording
    }
    
    pub fn get_position(&self) -> f64 {
        self.current_position
    }
    
    pub fn get_tempo(&self) -> f64 {
        self.tempo
    }
    
    pub fn get_sequence(&self) -> &Option<Sequence> {
        &self.sequence
    }
    
    pub fn get_sequence_mut(&mut self) -> &mut Option<Sequence> {
        &mut self.sequence
    }
    
    pub fn load_sequence(&mut self, sequence: Sequence) {
        self.stop(); // Stop playback/recording before loading
        self.tempo = sequence.tempo;
        self.sequence = Some(sequence);
    }
    
    pub fn save_sequence(&self) -> Option<&Sequence> {
        self.sequence.as_ref()
    }
}

// Pattern-based sequencer for more complex arrangements
#[allow(dead_code)]
pub struct PatternSequencer {
    patterns: HashMap<String, Pattern>,
    arrangement: Vec<ArrangementItem>,
    current_pattern: Option<String>,
    sequencer: Sequencer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct Pattern {
    pub name: String,
    pub length_beats: f64,
    pub events: Vec<SequenceEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct ArrangementItem {
    pub pattern_name: String,
    pub start_position: f64, // In beats
    pub repeat_count: u32,
}

#[allow(dead_code)]
impl PatternSequencer {
    pub fn new() -> Self {
        Self {
            patterns: HashMap::new(),
            arrangement: Vec::new(),
            current_pattern: None,
            sequencer: Sequencer::new(),
        }
    }
    
    pub fn add_pattern(&mut self, pattern: Pattern) {
        self.patterns.insert(pattern.name.clone(), pattern);
    }
    
    pub fn remove_pattern(&mut self, name: &str) {
        self.patterns.remove(name);
        
        // Remove from arrangement
        self.arrangement.retain(|item| item.pattern_name != name);
        
        // Clear current pattern if it was removed
        if self.current_pattern.as_ref() == Some(&name.to_string()) {
            self.current_pattern = None;
        }
    }
    
    pub fn add_to_arrangement(&mut self, pattern_name: String, position: f64, repeats: u32) {
        if self.patterns.contains_key(&pattern_name) {
            self.arrangement.push(ArrangementItem {
                pattern_name,
                start_position: position,
                repeat_count: repeats,
            });
            
            // Sort arrangement by position
            self.arrangement.sort_by(|a, b| {
                a.start_position.partial_cmp(&b.start_position).unwrap()
            });
        }
    }
    
    pub fn get_patterns(&self) -> &HashMap<String, Pattern> {
        &self.patterns
    }
    
    pub fn get_arrangement(&self) -> &[ArrangementItem] {
        &self.arrangement
    }
}