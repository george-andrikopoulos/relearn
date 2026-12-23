#[must_use]
pub fn first(v: &[u8]) -> u8 {
    unsafe { *v.as_ptr() } //~ unsafe_code
}
