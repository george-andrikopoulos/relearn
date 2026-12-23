//! fails: nobody heard
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
static HEARD: AtomicBool = AtomicBool::new(false);
#[tokio::test(start_paused = true)]
async fn a_dead_task_is_reported() {
    tokio::spawn(async { if true { panic!("in the task") } });
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    assert!(HEARD.load(SeqCst), "nobody heard");
}
