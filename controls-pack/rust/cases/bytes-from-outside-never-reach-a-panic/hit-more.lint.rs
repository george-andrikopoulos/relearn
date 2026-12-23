#[must_use]
pub fn first(b: &[u8]) -> u8 {
    *b.first().expect("a frame is never empty") //~ clippy::expect_used
}
#[must_use]
pub fn version(b: u8) -> u8 {
    if b != 1 { panic!("version {b}"); } //~ clippy::panic
    b
}
