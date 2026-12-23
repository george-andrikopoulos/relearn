use held::events::{Events, Next};
pub async fn follow(mut events: Events<u8>) -> u64 {
    let mut lost: u64 = 0;
    loop {
        match events.next().await {
            Next::Item(_event) => {}
            Next::Missed(n) => lost = lost.saturating_add(n),
            Next::Closed => return lost,
        }
    }
}
