//~ want: E0277
use {house_types::finding::Secret, std::process::Command};
pub fn sign_in(password: &Secret) { let _ = Command::new("tool").arg("--password").arg(password).spawn(); }
fn main() {}
