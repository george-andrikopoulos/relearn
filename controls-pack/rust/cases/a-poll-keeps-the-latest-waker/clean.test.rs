use held::{locked::Locked, testing::wakes_the_last_waker, waker::WakerSlot};
use std::{future::Future, pin::Pin, sync::Arc, task::{Context, Poll}};
struct Ready(Arc<Locked<(bool, WakerSlot)>>);
impl Future for Ready { type Output = (); fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
    self.0.with(|s| if s.0 { Poll::Ready(()) } else { s.1.park(cx) })
} }
#[test]
fn the_latest_waker_is_woken() {
    let state = Arc::new(Locked::new((false, WakerSlot::new())));
    wakes_the_last_waker(Ready(Arc::clone(&state)), || { if let Some(w) = state.with(|s| { s.0 = true; s.1.take() }) { w.wake(); } });
}
