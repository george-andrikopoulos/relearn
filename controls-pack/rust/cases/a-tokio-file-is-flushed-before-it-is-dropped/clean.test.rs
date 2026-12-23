use held::files::{flushed, flushed_now, write_with};
use std::io::Write as _;
use tokio::io::AsyncWriteExt as _;
#[tokio::test]
async fn a_write_that_cannot_work_is_an_error() {
    let f = std::env::temp_dir().join(format!("held-clean-{}", std::process::id()));
    write_with(&f, async |w| w.write_all(b"old").await).await.unwrap();
    assert_eq!(std::fs::read(&f).unwrap(), b"old"); // a BufWriter that is only dropped leaves 0 bytes
    let read_only = tokio::fs::File::open(&f).await.unwrap();
    let wrote = flushed(read_only, async |w| w.write_all(b"x").await).await;
    std::fs::remove_file(f).unwrap();
    assert!(wrote.is_err());
}
#[test]
fn the_last_write_of_std_too() {
    struct Full;
    impl std::io::Write for Full {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> { Err(std::io::Error::other("full")) }
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }
    assert!(flushed_now(std::io::BufWriter::new(Full), |w| w.write_all(b"x")).is_err());
}
