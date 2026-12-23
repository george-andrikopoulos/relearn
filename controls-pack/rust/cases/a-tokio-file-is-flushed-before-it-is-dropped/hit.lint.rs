use std::io;
use tokio::io::{AsyncWriteExt as _, BufWriter};
/// # Errors
/// Not when the last write fails.
pub async fn save(data: &[u8]) -> io::Result<()> {
    let mut f = tokio::fs::File::create("out").await?; //~ clippy::disallowed_methods
    f.write_all(data).await
}
/// # Errors
/// The same.
pub async fn append(data: &[u8]) -> io::Result<()> {
    let f = tokio::fs::OpenOptions::new().append(true).open("out").await?; //~ clippy::disallowed_methods
    BufWriter::new(f).write_all(data).await //~ clippy::disallowed_methods
}
/// # Errors
/// The same.
pub fn now(out: &mut Vec<u8>, data: &[u8]) -> io::Result<()> {
    io::Write::write_all(&mut std::io::BufWriter::new(out), data) //~ clippy::disallowed_methods
}
