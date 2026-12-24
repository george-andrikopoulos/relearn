//~ want: unused_must_use
#![deny(unused_must_use)]
use {house_types::progress::Progress, std::io::{self, Write}};
pub fn put(w: &mut impl Write, data: &[u8]) -> io::Result<()> {
    let mut done = Progress::of(data.len());
    while let Some(left) = done.left() { done.advance(w.write(&data[left])?); } // the answer for zero is dropped
    Ok(())
}
fn main() {}
