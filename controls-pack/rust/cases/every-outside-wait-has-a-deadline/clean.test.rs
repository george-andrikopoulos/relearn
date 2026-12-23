use std::time::Duration;
use tokio::{io::AsyncReadExt as _, time::{Instant, timeout}};
const LIMIT: Duration = Duration::from_millis(500);
async fn ask(mut peer: impl tokio::io::AsyncRead + Unpin) -> std::io::Result<u8> { held::wait::Timed::new(&mut peer, LIMIT).read_u8().await }
#[tokio::test(start_paused = true)]
async fn gives_up_at_the_limit() {
    let (near, _far) = tokio::io::duplex(8);
    let began = Instant::now();
    let answer = timeout(LIMIT * 2, ask(near)).await.expect("no limit of its own");
    assert_eq!(answer.unwrap_err().kind(), std::io::ErrorKind::TimedOut);
    assert_eq!(began.elapsed(), LIMIT);
}
