//~ want: clippy::arithmetic_side_effects
use std::time::Duration;
pub fn wait(base: Duration, attempt: u32, max: Duration) -> Duration {
    (base * 2u32.pow(attempt)).min(max) // the limit is tested after the growth
}
fn main() {}
