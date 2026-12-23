pub async fn hash() -> bool {
    tokio::task::spawn_blocking(|| ()).await.is_ok() //~ clippy::disallowed_methods
}
