/// The lint takes a constant divisor other than 0 for safe.
#[must_use]
pub const fn by_minus_one(m: i64) -> i64 {
    m / -1
}
