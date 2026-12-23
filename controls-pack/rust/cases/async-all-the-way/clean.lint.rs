use std::time::Duration;
pub async fn nap() {
    tokio::time::sleep(Duration::from_secs(1)).await;
}
pub async fn config() -> std::io::Result<String> {
    tokio::fs::read_to_string("x").await
}
