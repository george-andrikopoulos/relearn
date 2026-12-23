use std::time::{Duration, Instant};
#[must_use]
pub fn left(width: usize, used: usize) -> usize {
    width - used //~ clippy::arithmetic_side_effects
}
pub fn spend(balance: &mut u64, amount: u64) {
    *balance -= amount; //~ clippy::arithmetic_side_effects
}
#[must_use]
pub fn last(rows: &[u8]) -> usize {
    rows.len() - 1 //~ clippy::arithmetic_side_effects
}
#[must_use]
pub fn wait(limit: Duration, spent: Duration) -> Duration {
    limit - spent //~ clippy::arithmetic_side_effects clippy::unchecked_time_subtraction
}
#[must_use]
pub fn since(now: Instant, age: Duration) -> Instant {
    now - age //~ clippy::arithmetic_side_effects clippy::unchecked_time_subtraction
}
