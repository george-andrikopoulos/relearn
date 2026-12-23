#[must_use]
pub const fn size(m: i64) -> i64 {
    m.abs() //~ clippy::disallowed_methods
}
#[must_use]
pub const fn other_way(m: i32) -> i32 {
    -m //~ clippy::arithmetic_side_effects
}
#[must_use]
pub const fn share(m: i64, n: i64) -> i64 {
    m / n //~ clippy::arithmetic_side_effects
}
#[must_use]
pub fn all(v: &[i8]) -> Vec<i8> {
    v.iter().copied().map(std::ops::Neg::neg).collect() //~ clippy::disallowed_methods
}
#[must_use]
pub fn sizes(v: &[i64]) -> Vec<i64> {
    v.iter().copied().map(i64::abs).collect() //~ clippy::disallowed_methods
}
#[must_use]
pub const fn left(m: isize, n: isize) -> isize {
    m.rem_euclid(n) //~ clippy::disallowed_methods
}
#[must_use]
pub const fn as_unsigned(m: i32) -> u32 {
    m.abs() as u32 //~ clippy::cast_abs_to_unsigned clippy::cast_sign_loss clippy::disallowed_methods
}
