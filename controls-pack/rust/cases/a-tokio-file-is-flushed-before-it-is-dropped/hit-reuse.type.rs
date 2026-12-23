use held::files::flushed;
/// # Errors
/// When a write fails.
pub async fn once_more(f: tokio::fs::File) -> std::io::Result<()> {
    flushed(f, async |_f| Ok(())).await?;
    f.sync_all().await //~ E0382
}
