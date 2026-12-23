use std::task::{Context, Poll, Waker};
pub fn poll(ready: bool, waker: &mut Option<Waker>, cx: &Context<'_>) -> Poll<()> {
    if ready {
        return Poll::Ready(());
    }
    if waker.is_none() {
        *waker = Some(cx.waker().clone()); //~ clippy::disallowed_methods
    }
    Poll::Pending
}
