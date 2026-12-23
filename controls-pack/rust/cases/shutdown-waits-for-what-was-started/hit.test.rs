//! fails: accepted and not finished
use std::{sync::{Arc, atomic::{AtomicUsize, Ordering::SeqCst}}, time::Duration};
#[test]
fn what_was_accepted_is_finished() {
    let done = Arc::new(AtomicUsize::new(0));
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().start_paused(true).build().unwrap();
    rt.block_on(async {
        for _ in 0..10 { let done = Arc::clone(&done); tokio::spawn(async move { tokio::time::sleep(Duration::from_secs(1)).await; done.fetch_add(1, SeqCst); }); }
    });
    drop(rt);
    assert_eq!(done.load(SeqCst), 10, "accepted and not finished");
}
