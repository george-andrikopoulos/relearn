use {house_types::progress::Progress, std::io::{self, Write}};
struct Stuck;
impl Write for Stuck {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> { Ok(0) }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}
fn put(w: &mut impl Write, data: &[u8]) -> io::Result<()> {
    let mut done = Progress::of(data.len());
    while let Some(left) = done.left() { done.advance(w.write(&data[left])?)?; }
    Ok(())
}
fn main() { assert_eq!(put(&mut Stuck, b"data").map_err(|e| e.kind()), Err(io::ErrorKind::WriteZero)); }
