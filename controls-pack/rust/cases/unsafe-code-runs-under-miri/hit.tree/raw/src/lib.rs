/// First.
#[must_use]
pub fn first(v: &[u8; 4]) -> u8 {
    // SAFETY: the array has a first element.
    unsafe { *v.as_ptr() }
}
