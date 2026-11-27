use takumi_vid_dl::app;

#[test]
fn default_startup_uses_app_instead_of_hello_world() {
    let source = include_str!("../src/main.rs");
    assert!(!source.contains("Hello, world!"));
    assert!(source.contains("app::run()"));
}

#[test]
fn app_module_exposes_run() {
    let _ = app::run;
}
