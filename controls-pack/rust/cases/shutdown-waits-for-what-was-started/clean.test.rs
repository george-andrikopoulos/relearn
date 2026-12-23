use held::tasks::Tasks;
use std::{convert::Infallible, num::NonZeroUsize, sync::{Arc, atomic::{AtomicUsize, Ordering::SeqCst}}, time::Duration};
#[tokio::test(start_paused = true)]
async fn what_was_accepted_is_finished() {
    let done = Arc::new(AtomicUsize::new(0));
    let mut tasks = Tasks::new(NonZeroUsize::MAX, |_, _| ());
    for _ in 0..10 { let done = Arc::clone(&done); tasks.spawn("one", |_| async move { tokio::time::sleep(Duration::from_secs(1)).await; done.fetch_add(1, SeqCst); Ok::<(), Infallible>(()) }).await; }
    tasks.spawn("loop", |stop| async move { stop.cancelled().await; Ok::<(), Infallible>(()) }).await;
    tasks.finish(Duration::from_secs(8)).await.unwrap();
    assert_eq!(done.load(SeqCst), 10, "accepted and not finished");
}
#[tokio::test(start_paused = true)]
async fn what_does_not_end_is_named() {
    let mut tasks = Tasks::new(NonZeroUsize::MAX, |_, _| ());
    tasks.spawn("deaf", |_| async { std::future::pending::<()>().await; Ok::<(), Infallible>(()) }).await;
    assert_eq!(tasks.finish(Duration::from_secs(8)).await.unwrap_err().to_string(), "1 tasks were still running after 8s");
}
