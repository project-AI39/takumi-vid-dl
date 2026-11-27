use takumi_vid_dl::bootstrap;

#[test]
fn default_startup_uses_bootstrap_instead_of_hello_world() {
    let source = include_str!("../src/main.rs");
    assert!(!source.contains("Hello, world!"));
    assert!(source.contains("bootstrap::run()"));
}

#[test]
fn bootstrap_module_exposes_run() {
    let _ = bootstrap::run;
}
