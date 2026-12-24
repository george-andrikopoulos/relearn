use {house_types::finding::Secret, std::{io::Write, process::{Command, Stdio}}};
pub fn sign_in(password: &Secret) -> std::io::Result<()> {
    let mut child = Command::new("tool").arg("--password-stdin").stdin(Stdio::piped()).spawn()?;
    child.stdin.take().map_or(Ok(()), |mut to| to.write_all(password.expose().as_bytes()))
}
fn main() {}
