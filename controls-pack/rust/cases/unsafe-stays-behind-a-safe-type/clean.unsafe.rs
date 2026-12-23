/// # Safety
/// `p` is valid for reads.
#[must_use]
pub const unsafe fn read(p: *const u8) -> u8 {
    // SAFETY: the caller promises it.
    unsafe { *p }
}
