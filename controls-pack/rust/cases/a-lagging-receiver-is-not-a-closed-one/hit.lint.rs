use tokio::sync::broadcast::Receiver;
pub async fn follow(mut events: Receiver<u8>) -> u8 {
    let mut last = 0;
    while let Ok(event) = events.recv().await { //~ clippy::disallowed_methods
        last = event;
    }
    last
}
