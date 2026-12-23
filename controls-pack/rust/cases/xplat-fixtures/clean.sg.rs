#[test]
fn runs() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("input"), "x").unwrap();
    Command::new(env!("CARGO_BIN_EXE_tool")).status();
    assert_eq!(parse("/tmp/x"), Kind::Path);
}
