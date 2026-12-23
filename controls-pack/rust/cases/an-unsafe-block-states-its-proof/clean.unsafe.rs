/// # Safety
/// `p` is valid for reads of two bytes.
#[must_use]
pub const unsafe fn second(p: *const u8) -> u8 {
    // SAFETY: the caller promises two bytes, so one step stays inside.
    let next = unsafe { p.add(1) };
    // SAFETY: the caller promises that this byte can be read.
    unsafe { *next }
}
