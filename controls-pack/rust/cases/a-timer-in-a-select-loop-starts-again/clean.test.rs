use std::time::Duration;
use tokio::{sync::mpsc, time::{Instant, sleep, timeout}};
const LIMIT: Duration = Duration::from_millis(100);
async fn session(inbox: &mut mpsc::Receiver<()>) { let limit = sleep(LIMIT); tokio::pin!(limit); loop { tokio::select! { Some(()) = inbox.recv() => {}, () = &mut limit => return } } }
#[tokio::test(start_paused = true)]
async fn ends_at_the_limit_under_steady_traffic() {
    let (tx, mut rx) = mpsc::channel(1);
    let steady = async { loop { sleep(Duration::from_millis(10)).await; if tx.send(()).await.is_err() { std::future::pending::<()>().await; } } };
    let began = Instant::now();
    tokio::select! { ended = timeout(LIMIT * 5, session(&mut rx)) => assert!(ended.is_ok(), "no overall limit"), () = steady => {} }
    assert_eq!(began.elapsed(), LIMIT);
}
