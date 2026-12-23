/// Reads it.
///
/// # Safety
/// `p` points to a byte.
pub unsafe fn read(p: *const u8) -> u8 {
    *p //~ unsafe_op_in_unsafe_fn
}
