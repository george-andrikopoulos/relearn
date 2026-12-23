use std::time::Duration;
use tokio::time::Interval;
#[must_use]
pub fn beat() -> Interval {
    tokio::time::interval(Duration::from_secs(1)) //~ clippy::disallowed_methods
}
#[must_use]
pub fn beat_at() -> Interval {
    tokio::time::interval_at(tokio::time::Instant::now(), Duration::from_secs(1)) //~ clippy::disallowed_methods
}
