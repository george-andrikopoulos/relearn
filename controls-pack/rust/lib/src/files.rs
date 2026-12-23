//! R:a-tokio-file-is-flushed-before-it-is-dropped.
use std::{io, path::Path};
use tokio::{
    fs::File,
    io::{AsyncWrite, AsyncWriteExt as _, BufWriter},
};

/// Lends the writer to `body`, then flushes it and returns the error of the last write. The writer does not come back,
/// so it cannot be dropped without the flush.
///
/// # Errors
/// What `body` returns, or the write that had not finished.
pub async fn flushed<W, T>(mut writer: W, body: impl AsyncFnOnce(&mut W) -> io::Result<T>) -> io::Result<T>
where
    W: AsyncWrite + Unpin,
{
    let done = body(&mut writer).await?;
    writer.flush().await?;
    Ok(done)
}

/// Creates the file, lends a buffered writer to `body`, and flushes.
///
/// # Errors
/// As [`flushed`], and when the file cannot be created.
pub async fn write_with<T>(
    path: impl AsRef<Path>,
    body: impl AsyncFnOnce(&mut BufWriter<File>) -> io::Result<T>,
) -> io::Result<T> {
    #[expect(clippy::disallowed_methods, reason = "the one place: flushed() ends it")]
    let writer = BufWriter::new(File::create(path).await?);
    flushed(writer, body).await
}

/// The same for a `std` writer, whose `Drop` writes and throws the error away.
///
/// # Errors
/// What `body` returns, or the last write.
pub fn flushed_now<W: io::Write, T>(mut writer: W, body: impl FnOnce(&mut W) -> io::Result<T>) -> io::Result<T> {
    let done = body(&mut writer)?;
    writer.flush()?;
    Ok(done)
}
