//! fails: the error was lost
use tokio::io::AsyncWriteExt as _;
#[tokio::test]
async fn a_write_that_cannot_work_is_an_error() {
    let f = tempfile();
    let mut read_only = tokio::fs::File::open(&f).await.unwrap();
    let wrote = read_only.write_all(b"x").await;
    drop(read_only);
    std::fs::remove_file(f).unwrap();
    assert!(wrote.is_err(), "the error was lost");
}
fn tempfile() -> std::path::PathBuf {
    let f = std::env::temp_dir().join(format!("held-hit-{}", std::process::id()));
    std::fs::write(&f, "old").unwrap();
    f
}
