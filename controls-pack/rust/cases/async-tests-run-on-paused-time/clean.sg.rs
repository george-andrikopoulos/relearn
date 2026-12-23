#[tokio::test(start_paused = true)]
async fn gives_up() {
    tokio::time::sleep(Duration::from_millis(200)).await;
}
#[tokio::test]
async fn waits_for_the_event() {
    done.notified().await;
}
