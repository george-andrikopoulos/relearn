#[must_use]
pub fn written(buffer: &[u8], returned: u32) -> &[u8] {
    let n = usize::try_from(returned).unwrap_or(0);
    // SAFETY: wrong, the number may be what it needs and not what it wrote.
    unsafe { buffer.get_unchecked(..n) } //~ clippy::disallowed_methods
}
#[must_use]
pub fn panics(buffer: &[u8], returned: usize) -> &[u8] {
    &buffer[..returned] //~ clippy::indexing_slicing
}
#[must_use]
pub fn capacity(buffer: &[u8]) -> u32 {
    buffer.len() as u32 //~ clippy::cast_possible_truncation
}
