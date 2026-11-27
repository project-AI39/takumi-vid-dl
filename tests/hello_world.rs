use std::process::Command;

#[test]
fn prints_hello_world_without_arguments() {
    let output = Command::new(env!("CARGO_BIN_EXE_takumi-vid-dl"))
        .output()
        .expect("failed to execute takumi-vid-dl");

    assert!(output.status.success());
    assert_eq!(output.stdout.as_slice(), &b"Hello, world!\n"[..]);
    assert!(output.stderr.is_empty());
}
