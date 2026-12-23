use held::blocking::Blocking;
use std::{num::NonZeroUsize, sync::{Arc, atomic::{AtomicBool, Ordering::SeqCst}}, time::Duration};
#[tokio::test]
async fn stops_when_the_caller_gives_up() {
    let running = Arc::new(AtomicBool::new(true));
    let r = Arc::clone(&running);
    let blocking = Blocking::new(NonZeroUsize::MIN);
    let work = blocking.run(move |stop| { while !stop.requested() { std::thread::sleep(Duration::from_millis(1)); } r.store(false, SeqCst); });
    assert!(tokio::time::timeout(Duration::from_millis(20), work).await.is_err());
    assert_eq!(blocking.run(|_| 7).await, Ok(7), "the one place is free again, so the first has ended");
    assert!(!running.load(SeqCst), "still running");
}
