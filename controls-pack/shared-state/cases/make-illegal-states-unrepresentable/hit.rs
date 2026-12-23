//~ want: clippy::struct_excessive_bools
pub struct Job { pub running: bool, pub failed: bool, pub error: Option<String> } // failed, and no error?
fn main() {}
