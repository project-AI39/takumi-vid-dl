#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // Arguments present: run in the console the process was launched from (CLI mode).
    if args.len() > 1 {
        // The GUI subsystem does not create a console on double-click, so CLI mode
        // attaches to the launching console (cmd, PowerShell, Terminal, ...).
        #[cfg(windows)]
        attach_console();

        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        rt.block_on(async {
            if let Err(error) = app_lib::app::run().await {
                eprintln!("error: {error:#}");
                std::process::exit(1);
            }
        });
    } else {
        app_lib::run();
    }
}

#[cfg(windows)]
fn attach_console() {
    unsafe {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn AttachConsole(process_id: u32) -> i32;
            fn AllocConsole() -> i32;
        }

        const ATTACH_PARENT_PROCESS: u32 = u32::MAX;

        if AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
            // No parent console (for example a shortcut launched from Explorer).
            let _ = AllocConsole();
        }
        // Rust's stdio resolves the inherited handles on first use, so stdout
        // and stderr keep pointing at the launching console (or a pipe).
    }
}
