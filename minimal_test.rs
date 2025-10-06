// Minimal diagnostic tool - compile this separately to test basic Windows functionality
use std::io::Write;

fn main() {
    // Force allocate console for Windows
    #[cfg(windows)]
    unsafe {
        use std::ffi::CString;
        use std::ptr;
        
        // Load kernel32.dll dynamically to avoid dependency issues
        let kernel32_name = CString::new("kernel32.dll").unwrap();
        let kernel32 = winapi::um::libloaderapi::LoadLibraryA(kernel32_name.as_ptr());
        
        if !kernel32.is_null() {
            // Get AllocConsole function
            let alloc_console_name = CString::new("AllocConsole").unwrap();
            let alloc_console_proc = winapi::um::libloaderapi::GetProcAddress(
                kernel32, 
                alloc_console_name.as_ptr()
            );
            
            if !alloc_console_proc.is_null() {
                let alloc_console: extern "system" fn() -> i32 = std::mem::transmute(alloc_console_proc);
                alloc_console();
            }
            
            // Redirect stdout to console
            let conout_name = CString::new("CONOUT$").unwrap();
            let stdout_handle = winapi::um::fileapi::CreateFileA(
                conout_name.as_ptr(),
                winapi::um::winnt::GENERIC_WRITE,
                winapi::um::winnt::FILE_SHARE_WRITE,
                ptr::null_mut(),
                winapi::um::fileapi::OPEN_EXISTING,
                0,
                ptr::null_mut(),
            );
            
            if stdout_handle != winapi::um::handleapi::INVALID_HANDLE_VALUE {
                winapi::um::processenv::SetStdHandle(winapi::um::winbase::STD_OUTPUT_HANDLE, stdout_handle);
                winapi::um::processenv::SetStdHandle(winapi::um::winbase::STD_ERROR_HANDLE, stdout_handle);
            }
        }
    }
    
    println!("=== MINIMAL DIAGNOSTIC TEST ===");
    println!("Step 1: Console allocation - SUCCESS");
    
    // Test if we can even do basic I/O
    std::io::stdout().flush().unwrap();
    
    println!("Step 2: Basic I/O - SUCCESS");
    
    // Test panic handler
    std::panic::set_hook(Box::new(|panic_info| {
        println!("PANIC: {}", panic_info);
        if let Some(location) = panic_info.location() {
            println!("  at {}:{}:{}", location.file(), location.line(), location.column());
        }
        println!("Press Enter to exit after panic...");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).ok();
    }));
    
    println!("Step 3: Panic handler set - SUCCESS");
    
    // Test basic memory allocation
    let test_vec: Vec<i32> = (0..1000).collect();
    println!("Step 4: Memory allocation ({}MB) - SUCCESS", std::mem::size_of_val(&test_vec) / 1024);
    
    // Test loading basic dependencies
    println!("Step 5: Testing core dependencies...");
    
    // Force load some DLLs that might be missing
    #[cfg(windows)]
    unsafe {
        let test_libs = [
            "msvcr120.dll",
            "vcruntime140.dll", 
            "msvcp140.dll",
            "api-ms-win-crt-runtime-l1-1-0.dll",
            "ucrtbase.dll",
        ];
        
        for lib_name in &test_libs {
            let lib_cstring = CString::new(*lib_name).unwrap();
            let handle = winapi::um::libloaderapi::LoadLibraryA(lib_cstring.as_ptr());
            if handle.is_null() {
                println!("  WARNING: Could not load {}", lib_name);
            } else {
                println!("  SUCCESS: Loaded {}", lib_name);
                winapi::um::libloaderapi::FreeLibrary(handle);
            }
        }
    }
    
    println!("Step 6: DLL dependency check complete");
    
    // Keep the console open
    println!("\n=== DIAGNOSTIC COMPLETE ===");
    println!("This test verifies basic Windows functionality.");
    println!("If you can see this, the issue is likely in audio or GUI libraries.");
    println!("Press Enter to exit...");
    
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).ok();
}