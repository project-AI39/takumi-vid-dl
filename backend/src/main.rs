#![cfg_attr(windows, windows_subsystem = "windows")]

// GUI entry point. All shared processing lives in app_lib.
fn main() {
    app_lib::run();
}
