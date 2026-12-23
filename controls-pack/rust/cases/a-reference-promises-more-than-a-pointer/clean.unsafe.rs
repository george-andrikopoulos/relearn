use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
static COUNT: AtomicU32 = AtomicU32::new(0);
#[must_use]
pub fn count() -> u32 {
    COUNT.load(Relaxed)
}
/// # Safety
/// `at` is valid for reads of four bytes.
#[must_use]
pub const unsafe fn read(at: *const u8) -> u32 {
    // SAFETY: the caller promises the four bytes, and an array of bytes has no alignment.
    let bytes = unsafe { at.cast::<[u8; 4]>().read() };
    u32::from_ne_bytes(bytes)
}
