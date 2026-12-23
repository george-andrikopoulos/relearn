use held::events::{Events, Next};
use tokio::sync::broadcast;
#[tokio::test]
async fn goes_on_after_a_burst() {
    let (tx, rx) = broadcast::channel(1);
    for i in 0..5 { tx.send(i).unwrap(); }
    drop(tx);
    let (mut events, mut seen, mut missed) = (Events::new(rx), Vec::new(), 0);
    loop { match events.next().await { Next::Item(i) => seen.push(i), Next::Missed(n) => missed += n, Next::Closed => break } }
    assert_eq!((seen, missed), (vec![4], 4), "the reader stopped");
}
