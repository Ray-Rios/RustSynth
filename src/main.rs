use anyhow::Result;
use log::{info, error};

mod audio;
mod gui;
mod synthesis;
mod sequencer;
mod effects;
mod config;
mod midi;

use audio::AudioEngine;
use gui::SynthApp;
use config::Config;

fn main() -> Result<()> {
    // Initialize logging with more verbose output
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Debug)
        .init();
    
    // On Windows, allocate a console for debug output
    #[cfg(windows)]
    {
        unsafe {
            use winapi::um::consoleapi::AllocConsole;
            use winapi::um::wincon::{AttachConsole, ATTACH_PARENT_PROCESS};
            
            // Try to attach to parent console first, if that fails allocate new one
            if AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
                AllocConsole();
            }
        }
    }
    
    info!("Starting Rust Audio Synthesizer");
    
    // Wrap everything in a catch-all error handler
    let result = run_application();
    
    if let Err(e) = &result {
        error!("Application failed: {}", e);
        error!("Error chain:");
        let mut source = e.source();
        while let Some(err) = source {
            error!("  Caused by: {}", err);
            source = err.source();
        }
        
        // Keep console open on Windows for error viewing
        #[cfg(windows)]
        {
            println!("Press Enter to exit...");
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).ok();
        }
    }
    
    result
}

fn run_application() -> Result<()> {
    info!("Loading configuration...");
    
    // Load configuration
    let config = Config::load_or_default()?;
    info!("Configuration loaded successfully");
    
    info!("Initializing audio engine...");
    // Initialize audio engine with better error context
    let audio_engine = match AudioEngine::new(&config) {
        Ok(engine) => {
            info!("Audio engine initialized successfully");
            engine
        }
        Err(e) => {
            error!("Failed to initialize audio engine: {}", e);
            return Err(e.context("Audio engine initialization failed"));
        }
    };
    
    info!("Creating GUI application...");
    // Create and run the GUI application
    let app = match SynthApp::new(audio_engine, config) {
        Ok(app) => {
            info!("GUI application created successfully");
            app
        }
        Err(e) => {
            error!("Failed to create GUI application: {}", e);
            return Err(e.context("GUI application creation failed"));
        }
    };
    
    info!("Starting GUI...");
    // Run the GUI (this blocks until the application closes)
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("Rust Audio Synthesizer"),
        ..Default::default()
    };
    
    let gui_result = eframe::run_native(
        "Rust Audio Synthesizer",
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    );
    
    match gui_result {
        Ok(_) => {
            info!("Application closed normally");
            Ok(())
        }
        Err(e) => {
            error!("GUI execution failed: {}", e);
            Err(anyhow::anyhow!("Failed to run GUI: {}", e))
        }
    }
}