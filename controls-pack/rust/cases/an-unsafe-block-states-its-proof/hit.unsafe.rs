#[must_use]
pub fn first(p: &[u8]) -> u8 {
    let at = std::ptr::from_ref(p).cast::<u8>();
    unsafe { *at } //~ clippy::undocumented_unsafe_blocks
}
/// # Safety
/// `p` is valid for reads of two bytes.
#[must_use]
pub const unsafe fn second(p: *const u8) -> u8 {
    // SAFETY: the caller promises both bytes.
    unsafe { *p.add(1) } //~ clippy::multiple_unsafe_ops_per_block
}
#[must_use]
pub const unsafe fn silent(p: *const u8) -> u8 { //~ clippy::missing_safety_doc
    *p //~ unsafe_op_in_unsafe_fn
}
pub struct Buffer(*const u8);
unsafe impl Send for Buffer {} //~ clippy::undocumented_unsafe_blocks
