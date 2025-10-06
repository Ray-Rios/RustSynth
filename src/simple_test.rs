// Simple test version without audio or GUI
use std::panic;

fn main() {
    // Set up panic handler first
    panic::set_hook(Box::new(|panic_info| {
        // Force console allocation on Windows
        #[cfg(windows)]
        unsafe {
            winapi::um::consoleapi::AllocConsole();
        }
        
        println!("=== PANIC OCCURRED ===");
        println!("{}", panic_info);
        if let Some(location) = panic_info.location() {
            println!("Location: {}:{}:{}", location.file(), location.line(), location.column());
        }
        
        println!("Press Enter to exit...");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).ok();
    }));
    
    // Force console allocation on Windows
    #[cfg(windows)]
    unsafe {
        winapi::um::consoleapi::AllocConsole();
    }
    
    println!("=== SIMPLE TEST VERSION ===");
    println!("Testing basic Rust functionality...");
    
    // Test basic operations
    println!("✓ Console output works");
    
    // Test memory allocation
    let test_data: Vec<i32> = (0..1000).collect();
    println!("✓ Memory allocation works (allocated {} integers)", test_data.len());
    
    // Test string operations
    let test_string = format!("Test string with number: {}", 42);
    println!("✓ String formatting works: {}", test_string);
    
    // Test basic error handling
    let result: Result<i32, &str> = Ok(123);
    match result {
        Ok(value) => println!("✓ Result type works: {}", value),
        Err(e) => println!("✗ Unexpected error: {}", e),
    }
    
    println!("\n=== TEST COMPLETE ===");
    println!("If you can see this, basic Rust functionality works!");
    println!("The crash is likely in audio (CPAL) or GUI (egui/eframe) libraries.");
    println!("Press Enter to exit...");
    
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).ok();
}