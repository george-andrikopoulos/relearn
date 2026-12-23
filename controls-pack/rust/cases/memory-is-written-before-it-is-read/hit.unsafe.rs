use std::mem::MaybeUninit;
#[must_use]
pub fn buffer(size: usize) -> Vec<u8> {
    let mut buffer = Vec::with_capacity(size); //~ clippy::uninit_vec
    // SAFETY: wrong, nothing was written.
    unsafe { buffer.set_len(size) }; //~ clippy::disallowed_methods
    buffer
}
#[must_use]
pub fn nothing() -> &'static u8 {
    // SAFETY: wrong, a reference is never zero.
    unsafe { std::mem::zeroed() } //~ clippy::disallowed_methods invalid_value
}
#[must_use]
pub fn number() -> u32 {
    // SAFETY: wrong, nothing was written.
    unsafe { MaybeUninit::uninit().assume_init() } //~ clippy::uninit_assumed_init invalid_value
}
