//~ want: clippy::disallowed_types
//~ stub: url
pub fn log(address: &url::Url) { eprintln!("no answer from {address}"); }
fn main() {}
