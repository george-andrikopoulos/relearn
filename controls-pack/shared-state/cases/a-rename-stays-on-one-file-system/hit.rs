//~ want: clippy::disallowed_methods
pub fn temporary() -> std::path::PathBuf { std::env::temp_dir().join("config.part") }
fn main() {}
