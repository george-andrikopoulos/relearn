use std::mem::MaybeUninit;
#[must_use]
pub fn buffer(size: usize) -> Vec<u8> {
    vec![0; size]
}
#[must_use]
pub const fn number() -> u32 {
    let mut slot = MaybeUninit::uninit();
    *slot.write(7)
}
