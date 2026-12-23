use bytes::{Buf, Bytes};
#[must_use]
pub fn body(b: &[u8], at: usize, len: usize) -> &[u8] {
    &b[at..at + len] //~ clippy::indexing_slicing clippy::arithmetic_side_effects
}
#[must_use]
pub fn header(mut b: &[u8]) -> u32 {
    b.get_u32() //~ clippy::disallowed_methods
}
pub fn frame(b: &mut Bytes, len: usize) -> Bytes {
    b.split_to(len) //~ clippy::disallowed_methods
}
#[must_use]
pub fn rows(count: usize) -> Vec<u64> {
    Vec::with_capacity(count) //~ clippy::disallowed_methods
}
pub struct Day(u8);
impl From<u32> for Day { //~ clippy::fallible_impl_from
    fn from(v: u32) -> Self {
        Self(u8::try_from(v).unwrap()) //~ clippy::unwrap_used clippy::disallowed_methods[for-another-rule]
    }
}
#[must_use]
pub fn kind(b: u8) -> u8 {
    match b {
        0 | 1 => b,
        _ => unreachable!(), //~ clippy::unreachable
    }
}
