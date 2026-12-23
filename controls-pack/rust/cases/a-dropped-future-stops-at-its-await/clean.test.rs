use held::{locked::Locked, testing::cancel_everywhere};
use std::sync::Arc;
#[tokio::test(start_paused = true)]
async fn a_transfer_is_whole_wherever_it_stops() {
    cancel_everywhere(|| Arc::new(Locked::new((10, 0))), |s| { let s = Arc::clone(s); async move {
        tokio::task::yield_now().await;
        s.with(|s| { s.0 -= 1; s.1 += 1; });
        tokio::task::yield_now().await;
    } }, |s, polls| assert_eq!(s.with(|s| s.0 + s.1), 10, "dropped after {polls} polls")).await;
}
