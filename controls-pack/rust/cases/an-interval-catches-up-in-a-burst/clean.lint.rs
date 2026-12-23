use std::time::Duration;
use tokio::time::{Interval, MissedTickBehavior};
#[must_use]
pub fn beat() -> Interval {
    held::wait::every(Duration::from_secs(1), MissedTickBehavior::Delay)
}
