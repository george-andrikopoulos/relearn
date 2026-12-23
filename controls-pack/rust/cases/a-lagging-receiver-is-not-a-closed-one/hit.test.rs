//! fails: the reader stopped
use tokio::sync::broadcast;
#[tokio::test]
async fn goes_on_after_a_burst() {
    let (tx, mut rx) = broadcast::channel(1);
    for i in 0..5 { tx.send(i).unwrap(); }
    let mut seen = Vec::new();
    while let Ok(i) = rx.recv().await { seen.push(i); }
    assert_eq!(seen, [4], "the reader stopped");
}
