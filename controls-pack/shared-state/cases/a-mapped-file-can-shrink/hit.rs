//~ want: clippy::disallowed_methods
//~ stub: memmap2
pub fn log(file: &std::fs::File) -> std::io::Result<memmap2::Mmap> { unsafe { memmap2::Mmap::map(file) } }
fn main() {}
