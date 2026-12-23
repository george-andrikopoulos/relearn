use held::blocking::{Blocking, NeverBlocks};
use std::{num::NonZeroUsize, time::{Duration, Instant}};
#[tokio::test]
async fn never_holds_the_thread() {
    let blocking = Blocking::new(NonZeroUsize::MIN);
    let work = blocking.run(|_| { let t = Instant::now(); while t.elapsed() < Duration::from_millis(120) { std::hint::spin_loop(); } });
    assert_eq!(NeverBlocks::new(Duration::from_millis(50), work).await, Ok(()));
}
