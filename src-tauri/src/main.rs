// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // 引数がある場合は CLI モード (ASCII 追記行) で実行
    if args.len() > 1 {
        #[cfg(windows)]
        unsafe {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn AllocConsole() -> i32;
            }
            let _ = AllocConsole();
        }
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        rt.block_on(async {
            if let Err(error) = takumi_vid_dl::app::run().await {
                eprintln!("error: {error:#}");
                std::process::exit(1);
            }
        });
    } else {
        // GUI モード (Tauri)
        app_lib::run();
    }
}
