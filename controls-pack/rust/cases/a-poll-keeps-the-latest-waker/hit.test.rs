//! fails: polled last was not woken
use held::{locked::Locked, testing::wakes_the_last_waker};
use std::{future::Future, pin::Pin, sync::Arc, task::{Context, Poll, Waker}};
struct Ready(Arc<Locked<(bool, Option<Waker>)>>);
impl Future for Ready { type Output = (); fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
    self.0.with(|s| if s.0 { Poll::Ready(()) } else { s.1.get_or_insert_with(|| cx.waker().clone()); Poll::Pending })
} }
#[test]
fn the_latest_waker_is_woken() {
    let state = Arc::new(Locked::new((false, None::<Waker>)));
    wakes_the_last_waker(Ready(Arc::clone(&state)), || { if let Some(w) = state.with(|s| { s.0 = true; s.1.take() }) { w.wake(); } });
}
