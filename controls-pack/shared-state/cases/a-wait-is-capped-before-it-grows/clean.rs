use house_types::backoff::{Backoff, BackoffError};
use std::time::Duration;
fn main() -> Result<(), BackoffError> {
    let b = Backoff::new(Duration::from_micros(1), Duration::from_micros(50))?;
    for attempt in [0, 1, 40, 64, u32::MAX] {
        b.delay(attempt).sleep();
    }
    assert_eq!(b.delay(u32::MAX).get(), Duration::from_micros(50));
    Ok(())
}
