#[must_use]
pub const fn size(m: i64) -> u64 {
    m.unsigned_abs()
}
#[must_use]
pub const fn signed(m: i64) -> Option<i64> {
    m.checked_abs()
}
#[must_use]
pub const fn other_way(m: i64) -> Option<i64> {
    m.checked_neg()
}
#[must_use]
pub const fn half(m: i64) -> i64 {
    m / 2
}
#[must_use]
pub const fn length(x: f64) -> f64 {
    x.abs()
}
