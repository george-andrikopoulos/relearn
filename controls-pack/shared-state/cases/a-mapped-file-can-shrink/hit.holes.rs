//~ want: clippy::disallowed_methods
//~ stub: memmap2
pub fn make(file: &std::fs::File) -> std::io::Result<memmap2::MmapMut> {
    file.set_len(1 << 30)?; // it reserves nothing
    unsafe { memmap2::MmapMut::map_mut(file) }
}
fn main() {}
