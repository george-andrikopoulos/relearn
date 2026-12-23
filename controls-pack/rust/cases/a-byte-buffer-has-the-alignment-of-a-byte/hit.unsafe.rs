#[derive(Clone, Copy)]
#[repr(C)]
pub struct Rec { len: u32, id: u32 }
#[must_use]
pub fn borrowed(b: &[u8; 8]) -> &Rec {
    // SAFETY: wrong on purpose: b need not be aligned.
    unsafe { &*b.as_ptr().cast::<Rec>() } //~ clippy::cast_ptr_alignment
}
#[must_use]
pub fn read(b: &[u8; 8]) -> Rec {
    // SAFETY: wrong on purpose: read() wants an aligned address too.
    unsafe { (b.as_ptr() as *const Rec).read() } //~ clippy::cast_ptr_alignment
}
#[must_use]
pub fn wider(b: &[u8; 8]) -> u32 {
    // SAFETY: wrong on purpose.
    unsafe { *b.as_ptr().cast::<u32>() } //~ clippy::cast_ptr_alignment
}
