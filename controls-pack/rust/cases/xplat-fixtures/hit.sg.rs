#[test]
fn runs() {
    std::fs::write("/tmp/input", "x").unwrap(); //~ host-path-in-a-test
    Command::new("target/debug/tool").status(); //~ host-path-in-a-test
    std::fs::read(r"C:\data\x"); //~ host-path-in-a-test
}
