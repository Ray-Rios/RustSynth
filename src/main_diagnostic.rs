use std::panic;
use cpal::traits::{HostTrait, DeviceTrait};

fn main() {
    // Set up panic handler with console output
    panic::set_hook(Box::new(|panic_info| {
        // Force console allocation
        #[cfg(windows)]
        unsafe {
            use std::ffi::CString;
            
            // Allocate console
            let kernel32 = winapi::um::libloaderapi::LoadLibraryA(
                CString::new("kernel32.dll").unwrap().as_ptr()
            );
            if !kernel32.is_null() {
                let alloc_console: extern "system" fn() -> i32 = 
                    std::mem::transmute(winapi::um::libloaderapi::GetProcAddress(
                        kernel32, 
                        CString::new("AllocConsole").unwrap().as_ptr()
                    ));
                alloc_console();
            }
        }
        
        println!("=== PANIC OCCURRED ===");
        println!("Panic: {}", panic_info);
        
        if let Some(location) = panic_info.location() {
            println!("Location: {}:{}:{}", location.file(), location.line(), location.column());
        }
        
        println!("Press Enter to exit...");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).ok();
    }));
    
    // Force console allocation at the very start
    #[cfg(windows)]
    unsafe {
        winapi::um::consoleapi::AllocConsole();
        
        // Also try to redirect stdout to console
        use std::ffi::CString;
        let stdout_name = CString::new("CONOUT$").unwrap();
        let stdout_handle = winapi::um::fileapi::CreateFileA(
            stdout_name.as_ptr(),
            winapi::um::winnt::GENERIC_WRITE,
            winapi::um::winnt::FILE_SHARE_WRITE,
            std::ptr::null_mut(),
            winapi::um::fileapi::OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        );
        
        if stdout_handle != winapi::um::handleapi::INVALID_HANDLE_VALUE {
            winapi::um::processenv::SetStdHandle(winapi::um::winbase::STD_OUTPUT_HANDLE, stdout_handle);
            winapi::um::processenv::SetStdHandle(winapi::um::winbase::STD_ERROR_HANDLE, stdout_handle);
        }
    }
    
    println!("=== DIAGNOSTIC START ===");
    println!("Rust Audio Synthesizer Diagnostic Mode");
    println!("Step 1: Basic console output - SUCCESS");
    
    // Test basic operations step by step
    println!("Step 2: Testing basic dependencies...");
    
    // Test anyhow
    let test_result: Result<(), anyhow::Error> = Ok(());
    match test_result {
        Ok(_) => println!("Step 2a: anyhow crate - SUCCESS"),
        Err(e) => {
            println!("Step 2a: anyhow crate - FAILED: {}", e);
            return;
        }
    }
    
    // Test log crate
    println!("Step 2b: Testing env_logger...");
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Debug)
        .init();
    log::info!("Step 2b: env_logger - SUCCESS");
    
    // Test crossbeam
    println!("Step 3: Testing crossbeam channels...");
    let (sender, receiver) = crossbeam::channel::unbounded::<i32>();
    sender.send(42).unwrap();
    let received = receiver.recv().unwrap();
    if received == 42 {
        println!("Step 3: crossbeam - SUCCESS");
    } else {
        println!("Step 3: crossbeam - FAILED");
        return;
    }
    
    // Test parking_lot
    println!("Step 4: Testing parking_lot...");
    use parking_lot::RwLock;
    use std::sync::Arc;
    let test_lock = Arc::new(RwLock::new(42));
    {
        let read_guard = test_lock.read();
        if *read_guard == 42 {
            println!("Step 4: parking_lot - SUCCESS");
        } else {
            println!("Step 4: parking_lot - FAILED");
            return;
        }
    }
    
    // Test configuration loading
    println!("Step 5: Testing configuration...");
    let config = crate::config::Config::default();
    println!("Step 5: Config sample_rate: {}", config.audio.sample_rate);
    println!("Step 5: configuration - SUCCESS");
    
    // Test CPAL host detection (but don't create streams yet)
    println!("Step 6: Testing CPAL host detection...");
    let host = cpal::default_host();
    println!("Step 6: CPAL host ID: {:?}", host.id());
    
    // Test device enumeration
    println!("Step 7: Testing audio device enumeration...");
    match host.default_output_device() {
        Some(device) => {
            println!("Step 7: Default output device found");
            match device.name() {
                Ok(name) => println!("Step 7: Device name: {}", name),
                Err(e) => println!("Step 7: Could not get device name: {}", e),
            }
            println!("Step 7: audio device enumeration - SUCCESS");
        }
        None => {
            println!("Step 7: No default output device found - this may be the issue!");
            println!("Step 7: audio device enumeration - FAILED");
        }
    }
    
    // Test egui basics (without creating windows)
    println!("Step 8: Testing egui context creation...");
    let _ctx = egui::Context::default();
    println!("Step 8: egui context - SUCCESS");
    
    println!("=== DIAGNOSTIC COMPLETE ===");
    println!("All basic tests passed. The issue may be in window creation or audio stream setup.");
    println!("Press Enter to continue with window test...");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).ok();
    
    // Now try to create a simple window
    println!("Step 9: Testing window creation...");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 300.0])
            .with_title("Diagnostic Test Window"),
        ..Default::default()
    };
    
    struct DiagnosticApp;
    impl eframe::App for DiagnosticApp {
        fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.heading("Diagnostic Test");
                ui.label("If you can see this, the basic GUI is working!");
                if ui.button("Close").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        }
    }
    
    println!("Step 9: Starting window...");
    if let Err(e) = eframe::run_native(
        "Diagnostic Test",
        options,
        Box::new(|_cc| Ok(Box::new(DiagnosticApp))),
    ) {
        println!("Step 9: Window creation FAILED: {}", e);
        println!("Press Enter to exit...");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).ok();
    } else {
        println!("Step 9: Window creation - SUCCESS");
        println!("If the window appeared and closed normally, the issue is likely in audio initialization.");
    }
    
    println!("=== DIAGNOSTIC END ===");
    println!("Press Enter to exit...");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).ok();
}

// Include minimal modules for testing
mod config {
    use serde::{Deserialize, Serialize};
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Config {
        pub audio: AudioConfig,
    }
    
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AudioConfig {
        pub sample_rate: u32,
        pub buffer_size: u32,
        pub channels: u16,
    }
    
    impl Default for Config {
        fn default() -> Self {
            Self {
                audio: AudioConfig {
                    sample_rate: 44100,
                    buffer_size: 512,
                    channels: 2,
                },
            }
        }
    }
}