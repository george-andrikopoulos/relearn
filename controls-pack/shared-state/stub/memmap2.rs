//! The two calls that the bans name, with the signatures of memmap2 0.9, so that the cases need no download.
use std::{fs::File, io::Result};
pub struct Mmap;
pub struct MmapMut;
impl Mmap {
    /// # Safety
    /// As in memmap2.
    pub unsafe fn map(_: &File) -> Result<Mmap> { Ok(Mmap) }
}
impl MmapMut {
    /// # Safety
    /// As in memmap2.
    pub unsafe fn map_mut(_: &File) -> Result<MmapMut> { Ok(MmapMut) }
}
