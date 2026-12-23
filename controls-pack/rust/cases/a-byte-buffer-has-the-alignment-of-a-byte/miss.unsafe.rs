use std::ffi::c_void;
/// The lint knows no alignment of `c_void`.
#[must_use]
pub fn through_void(b: &[u8; 4]) -> u32 {
    let any = b.as_ptr().cast::<c_void>();
    // SAFETY: wrong on purpose.
    unsafe { *any.cast::<u32>() }
}
