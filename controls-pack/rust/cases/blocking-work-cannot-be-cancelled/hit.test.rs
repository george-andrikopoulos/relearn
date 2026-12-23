//! fails: still running
use std::{sync::{Arc, atomic::{AtomicBool, Ordering::SeqCst}}, time::Duration};
#[tokio::test]
async fn stops_when_the_caller_gives_up() {
    let (running, end) = (Arc::new(AtomicBool::new(true)), Arc::new(AtomicBool::new(false)));
    let (r, e) = (Arc::clone(&running), Arc::clone(&end));
    let work = tokio::task::spawn_blocking(move || { while !e.load(SeqCst) { std::thread::sleep(Duration::from_millis(1)); } r.store(false, SeqCst); });
    assert!(tokio::time::timeout(Duration::from_millis(20), work).await.is_err());
    tokio::time::sleep(Duration::from_millis(500)).await;
    let still = running.load(SeqCst);
    end.store(true, SeqCst);
    assert!(!still, "still running");
}
