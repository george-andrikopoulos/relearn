use held::files::write_with;
use std::io;
use tokio::io::AsyncWriteExt as _;
/// # Errors
/// Any write, the last one too.
pub async fn save(parts: &[&[u8]]) -> io::Result<()> {
    write_with("out", async |f| {
        for part in parts {
            f.write_all(part).await?;
        }
        Ok(())
    })
    .await
}
/// # Errors
/// The write.
pub async fn whole(data: &[u8]) -> io::Result<()> {
    tokio::fs::write("out", data).await
}
