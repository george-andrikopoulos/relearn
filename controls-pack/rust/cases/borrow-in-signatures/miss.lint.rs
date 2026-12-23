// What this control does not see: an async function, and a method of a trait impl.
pub async fn greet(name: String) -> usize {
    tokio::task::yield_now().await;
    name.len()
}
