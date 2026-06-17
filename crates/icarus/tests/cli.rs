#[test]
fn version_flag_prints_version() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_icarus"))
        .arg("--version")
        .output()
        .expect("run icarus --version");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("icarus"));
}
