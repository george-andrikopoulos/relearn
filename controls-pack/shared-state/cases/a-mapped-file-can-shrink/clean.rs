//~ stub: memmap2
use {memmap2::Mmap, std::{fs::File, io}};
/// The one mapping of this program: the build makes this file, and nothing shortens it.
#[expect(clippy::disallowed_methods, reason = "nobody shortens this file: it is installed read only")]
pub fn table(file: &File) -> io::Result<Mmap> {
    // SAFETY: the file is installed read only, and no other process writes it.
    unsafe { Mmap::map(file) }
}
fn main() {}
