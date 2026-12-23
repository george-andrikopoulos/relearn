use held::events::{Events, Next};
pub async fn follow(mut events: Events<u8>) {
    while let Ok(event) = events.next().await { //~ E0308
        drop::<u8>(event);
    }
}
pub async fn forgets(mut events: Events<u8>) -> u8 {
    match events.next().await { //~ E0004
        Next::Item(event) => event,
        Next::Closed => 0,
    }
}
