//! fails: at once
use std::{sync::{Arc, atomic::{AtomicUsize, Ordering::SeqCst}}, time::Duration};
#[tokio::test(start_paused = true)]
async fn never_more_than_the_limit() {
    let (now, most) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..50 {
        let (now, most) = (Arc::clone(&now), Arc::clone(&most));
        tasks.spawn(async move { most.fetch_max(now.fetch_add(1, SeqCst) + 1, SeqCst); tokio::time::sleep(Duration::from_millis(1)).await; now.fetch_sub(1, SeqCst); });
    }
    tasks.join_all().await;
    assert!(most.load(SeqCst) <= 4, "{most:?} at once");
}
