//! fails: blocked the thread
// Sees what no lint can: computation, and a blocking call inside a dependency.
use held::blocking::NeverBlocks;
use std::time::{Duration, Instant};
#[tokio::test]
async fn never_holds_the_thread() {
    NeverBlocks::new(Duration::from_millis(50), async {
        tokio::task::yield_now().await;
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(120) { std::hint::spin_loop(); }
    }).await;
}
