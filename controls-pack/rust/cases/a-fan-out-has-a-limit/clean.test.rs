use held::tasks::Tasks;
use std::{convert::Infallible, num::NonZeroUsize, sync::{Arc, atomic::{AtomicUsize, Ordering::SeqCst}}, time::Duration};
#[tokio::test(start_paused = true)]
async fn never_more_than_the_limit() {
    let (now, most, ran) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let mut tasks = Tasks::new(NonZeroUsize::new(4).unwrap(), |name, end| panic!("{name}: {end:?}"));
    for _ in 0..50 {
        let (now, most, ran) = (Arc::clone(&now), Arc::clone(&most), Arc::clone(&ran));
        tasks.spawn("one", |_stop| async move { most.fetch_max(now.fetch_add(1, SeqCst) + 1, SeqCst); tokio::time::sleep(Duration::from_millis(1)).await; now.fetch_sub(1, SeqCst); ran.fetch_add(1, SeqCst); Ok::<(), Infallible>(()) }).await;
    }
    tasks.finish(Duration::from_secs(1)).await.unwrap();
    assert!(most.load(SeqCst) <= 4, "{most:?} at once");
    assert_eq!(ran.load(SeqCst), 50);
}
