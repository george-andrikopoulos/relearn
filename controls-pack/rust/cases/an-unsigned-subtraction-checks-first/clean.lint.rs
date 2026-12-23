use std::time::{Duration, Instant};
#[must_use]
pub const fn left(row: &[u8], used: usize) -> usize {
    row.len().saturating_sub(used)
}
#[must_use]
pub fn since(now: Instant, age: Duration) -> Option<Instant> {
    now.checked_sub(age)
}
#[must_use]
pub const fn last(rows: &[u8]) -> Option<&u8> {
    rows.last()
}
