use std::time::Duration;
use tokio::time::{Instant, Interval, sleep};
fn beat() -> Interval { held::wait::every(Duration::from_millis(10), tokio::time::MissedTickBehavior::Delay) }
#[tokio::test(start_paused = true)]
async fn no_burst_after_a_stall() {
    let mut beat = beat();
    beat.tick().await; sleep(Duration::from_millis(95)).await; beat.tick().await;
    for _ in 0..5 { let t = Instant::now(); beat.tick().await; assert!(t.elapsed() >= Duration::from_millis(5), "burst: {:?}", t.elapsed()); }
}
