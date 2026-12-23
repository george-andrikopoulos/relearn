use futures::StreamExt as _;
pub async fn fetch(id: u8) -> u8 {
    tokio::task::yield_now().await;
    id
}
pub async fn all(ids: &[u8]) -> Vec<u8> {
    futures::stream::iter(ids).map(|id| fetch(*id)).buffer_unordered(4).collect().await
}
