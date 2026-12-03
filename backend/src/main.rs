fn main() {
    let args: Vec<String> = std::env::args().collect();
    // Arguments present: run in the console the process was launched from (CLI mode).
    if args.len() > 1 {
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        rt.block_on(async {
            if let Err(error) = app_lib::app::run().await {
                eprintln!("error: {error:#}");
                std::process::exit(1);
            }
        });
    } else {
        // GUI mode: hide the console inherited from the launcher (Windows only).
        #[cfg(windows)]
        hide_console();
        app_lib::run();
    }
}

#[cfg(windows)]
fn hide_console() {
    unsafe {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn GetConsoleWindow() -> *mut std::ffi::c_void;
            fn ShowWindow(hwnd: *mut std::ffi::c_void, cmd: i32) -> i32;
        }
        let hwnd = GetConsoleWindow();
        if !hwnd.is_null() {
            const SW_HIDE: i32 = 0;
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
}
