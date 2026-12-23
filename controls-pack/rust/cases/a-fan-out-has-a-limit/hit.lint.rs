use futures::{future::join_all, stream::FuturesUnordered};
use tokio::task::JoinSet;
pub async fn fetch(id: u8) -> u8 {
    tokio::task::yield_now().await;
    id
}
pub async fn all(ids: &[u8]) -> Vec<u8> {
    join_all(ids.iter().map(|id| fetch(*id))).await //~ clippy::disallowed_methods
}
pub fn set(ids: &[u8], tasks: &mut JoinSet<u8>) {
    for id in ids {
        let _handle: tokio::task::AbortHandle = tasks.spawn(fetch(*id)); //~ clippy::disallowed_methods
    }
}
pub fn unordered(ids: &[u8]) {
    let all = FuturesUnordered::new();
    for id in ids {
        all.push(fetch(*id)); //~ clippy::disallowed_methods
    }
}
